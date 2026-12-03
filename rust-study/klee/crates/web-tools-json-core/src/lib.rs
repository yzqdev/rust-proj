//! Core logic for converting JSON into TOML.
//!
//! All entry points (Rust API, CLI, WASM) call the same implementation in this
//! crate so behavior stays identical across targets.

use serde_json::{Map, Number, Value};
use std::fmt::Write as _;
use thiserror::Error;

/// Conversion modes supported by the core library.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ConvertMode {
    /// Reject data that cannot be represented losslessly in TOML.
    #[default]
    Strict,
    /// Skip object entries whose values have no TOML representation (`null`).
    Compatible,
}

/// Structured conversion error.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ConvertError {
    #[error("invalid JSON: {0}")]
    InvalidJson(String),
    #[error("at '{path}': {kind}")]
    Incompatible {
        path: String,
        kind: IncompatibleKind,
    },
    #[error("failed to render TOML: {0}")]
    Render(String),
}

/// Kinds of JSON values that cannot be represented losslessly in TOML.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum IncompatibleKind {
    #[error("TOML has no null type; use compatible mode to omit this entry")]
    Null,
    #[error("object key must be a non-empty string without control characters")]
    InvalidKey,
    #[error("integer is outside TOML's signed 64-bit range: {0}")]
    IntegerOutOfRange(String),
    #[error("non-finite floating point numbers are not valid TOML")]
    NonFiniteNumber,
    #[error("top-level JSON value must be an object, found {0}")]
    TopLevelNotObject(&'static str),
}

/// Convert a JSON string to a TOML string using [`ConvertMode::Strict`].
///
/// # Examples
///
/// ```
/// use web_tools_json_core::json_to_toml;
///
/// let out = json_to_toml(r#"{"name":"示例","enabled":true}"#).unwrap();
/// assert!(out.contains("\"name\" = \"示例\""));
/// assert!(out.contains("\"enabled\" = true"));
/// ```
pub fn json_to_toml(input: &str) -> Result<String, ConvertError> {
    json_to_toml_with_mode(input, ConvertMode::default())
}

/// Convert a JSON string to a TOML string with an explicit [`ConvertMode`].
pub fn json_to_toml_with_mode(input: &str, mode: ConvertMode) -> Result<String, ConvertError> {
    let value =
        serde_json::from_str(input).map_err(|e| ConvertError::InvalidJson(e.to_string()))?;
    value_to_toml_with_mode(&value, mode)
}

/// Convert a [`serde_json::Value`] to a TOML string using [`ConvertMode::Strict`].
pub fn value_to_toml(value: &Value) -> Result<String, ConvertError> {
    value_to_toml_with_mode(value, ConvertMode::default())
}

/// Convert a [`serde_json::Value`] to a TOML string with an explicit [`ConvertMode`].
pub fn value_to_toml_with_mode(value: &Value, mode: ConvertMode) -> Result<String, ConvertError> {
    let table = match value {
        Value::Object(map) => map,
        other => {
            return Err(ConvertError::Incompatible {
                path: "$".to_string(),
                kind: IncompatibleKind::TopLevelNotObject(value_kind(other)),
            })
        }
    };

    let mut out = String::new();
    let mut context = RenderContext {
        output: &mut out,
        mode,
    };
    context.render_table_body(table, "$", &[])?;
    toml::from_str::<toml::Value>(&out)
        .map_err(|e| ConvertError::Render(format!("generated TOML is invalid: {e}")))?;
    Ok(out)
}

/// Convert a JSON file to a TOML file.
///
/// Parent directories of `output` are created when needed. Existing files are
/// overwritten; check the destination before calling when overwrite must be
/// avoided.
pub fn json_file_to_toml_file(
    input: impl AsRef<std::path::Path>,
    output: impl AsRef<std::path::Path>,
) -> Result<(), FileConvertError> {
    json_file_to_toml_file_with_mode(input, output, ConvertMode::default())
}

/// Convert a JSON file to a TOML file with an explicit [`ConvertMode`].
pub fn json_file_to_toml_file_with_mode(
    input: impl AsRef<std::path::Path>,
    output: impl AsRef<std::path::Path>,
    mode: ConvertMode,
) -> Result<(), FileConvertError> {
    let bytes = std::fs::read(input).map_err(FileConvertError::Read)?;
    let text = std::str::from_utf8(&bytes).map_err(|_| FileConvertError::Utf8)?;
    let toml = json_to_toml_with_mode(text, mode).map_err(FileConvertError::Convert)?;
    if let Some(parent) = output.as_ref().parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(FileConvertError::Write)?;
        }
    }
    std::fs::write(output, toml).map_err(FileConvertError::Write)
}

/// File-based conversion error.
#[derive(Debug, Error)]
pub enum FileConvertError {
    #[error("failed to read input file: {0}")]
    Read(std::io::Error),
    #[error("input file is not valid UTF-8")]
    Utf8,
    #[error("{0}")]
    Convert(#[from] ConvertError),
    #[error("failed to write output file: {0}")]
    Write(std::io::Error),
}

struct RenderContext<'a> {
    output: &'a mut String,
    mode: ConvertMode,
}

impl RenderContext<'_> {
    /// `key_path` contains already-quoted key segments for the current table.
    fn render_table_body(
        &mut self,
        map: &Map<String, Value>,
        value_path: &str,
        key_path: &[String],
    ) -> Result<(), ConvertError> {
        self.render_scalar_entries(map, value_path)?;

        for (key, value) in map {
            let child_value_path = join_path(value_path, key);
            let quoted_key = format_key(key, &child_value_path, self.mode)?;
            let mut child_key_path = key_path.to_vec();
            child_key_path.push(quoted_key.clone());

            match value {
                Value::Object(child) => {
                    self.render_table_header(&child_key_path)?;
                    self.render_table_body(child, &child_value_path, &child_key_path)?;
                }
                Value::Array(items) if is_array_of_tables(items) => {
                    for (index, item) in items.iter().enumerate() {
                        let item_path = format!("{child_value_path}[{index}]");
                        self.render_array_table_header(&child_key_path)?;
                        if let Value::Object(child) = item {
                            self.render_table_body(child, &item_path, &child_key_path)?;
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn render_scalar_entries(
        &mut self,
        map: &Map<String, Value>,
        path: &str,
    ) -> Result<(), ConvertError> {
        for (key, value) in map {
            let value_path = join_path(path, key);
            let quoted_key = format_key(key, &value_path, self.mode)?;
            match value {
                Value::Null => {
                    if self.mode == ConvertMode::Strict {
                        return Err(ConvertError::Incompatible {
                            path: value_path,
                            kind: IncompatibleKind::Null,
                        });
                    }
                }
                Value::Object(_) => {}
                Value::Array(items) if is_array_of_tables(items) => {}
                Value::Array(items) => {
                    let rendered = self.render_array(items, &value_path)?;
                    self.write_key_value(&quoted_key, &rendered)?;
                }
                Value::Bool(v) => {
                    self.write_key_value(&quoted_key, if *v { "true" } else { "false" })?
                }
                Value::Number(n) => {
                    let rendered = self.render_number(n, &value_path)?;
                    self.write_key_value(&quoted_key, &rendered)?;
                }
                Value::String(s) => self.write_key_value(&quoted_key, &render_string(s))?,
            }
        }
        Ok(())
    }

    fn write_key_value(&mut self, key: &str, value: &str) -> Result<(), ConvertError> {
        writeln!(self.output, "{key} = {value}").map_err(|e| ConvertError::Render(e.to_string()))
    }

    fn render_table_header(&mut self, key_path: &[String]) -> Result<(), ConvertError> {
        writeln!(self.output, "\n[{}]", key_path.join("."))
            .map_err(|e| ConvertError::Render(e.to_string()))
    }

    fn render_array_table_header(&mut self, key_path: &[String]) -> Result<(), ConvertError> {
        writeln!(self.output, "\n[[{}]]", key_path.join("."))
            .map_err(|e| ConvertError::Render(e.to_string()))
    }

    fn render_array(&mut self, items: &[Value], path: &str) -> Result<String, ConvertError> {
        let mut parts = Vec::with_capacity(items.len());
        for (index, item) in items.iter().enumerate() {
            let item_path = format!("{path}[{index}]");
            match item {
                Value::Null => {
                    if self.mode == ConvertMode::Strict {
                        return Err(ConvertError::Incompatible {
                            path: item_path,
                            kind: IncompatibleKind::Null,
                        });
                    }
                }
                Value::Bool(v) => parts.push(if *v { "true" } else { "false" }.to_string()),
                Value::Number(n) => parts.push(self.render_number(n, &item_path)?),
                Value::String(s) => parts.push(render_string(s)),
                Value::Array(inner) => parts.push(self.render_array(inner, &item_path)?),
                Value::Object(map) => parts.push(self.render_inline_table(map, &item_path)?),
            }
        }
        Ok(format!("[{}]", parts.join(", ")))
    }

    fn render_inline_table(
        &mut self,
        map: &Map<String, Value>,
        path: &str,
    ) -> Result<String, ConvertError> {
        let mut parts = Vec::with_capacity(map.len());
        for (key, value) in map {
            let value_path = join_path(path, key);
            let quoted_key = format_key(key, &value_path, self.mode)?;
            let rendered = match value {
                Value::Null => {
                    if self.mode == ConvertMode::Strict {
                        return Err(ConvertError::Incompatible {
                            path: value_path,
                            kind: IncompatibleKind::Null,
                        });
                    }
                    continue;
                }
                Value::Object(child) => self.render_inline_table(child, &value_path)?,
                Value::Array(items) => self.render_array(items, &value_path)?,
                Value::Bool(v) => if *v { "true" } else { "false" }.to_string(),
                Value::Number(n) => self.render_number(n, &value_path)?,
                Value::String(s) => render_string(s),
            };
            parts.push(format!("{quoted_key} = {rendered}"));
        }
        Ok(format!("{{ {} }}", parts.join(", ")))
    }

    fn render_number(&self, n: &Number, path: &str) -> Result<String, ConvertError> {
        if let Some(i) = n.as_i64() {
            return Ok(i.to_string());
        }
        if let Some(u) = n.as_u64() {
            if u <= i64::MAX as u64 {
                return Ok(u.to_string());
            }
            return Err(ConvertError::Incompatible {
                path: path.to_string(),
                kind: IncompatibleKind::IntegerOutOfRange(u.to_string()),
            });
        }
        if let Some(f) = n.as_f64() {
            if !f.is_finite() {
                return Err(ConvertError::Incompatible {
                    path: path.to_string(),
                    kind: IncompatibleKind::NonFiniteNumber,
                });
            }
            let mut text = format!("{f:?}");
            if !text.contains('.') && !text.contains('e') && !text.contains('E') {
                text.push_str(".0");
            }
            return Ok(text);
        }
        Err(ConvertError::Incompatible {
            path: path.to_string(),
            kind: IncompatibleKind::NonFiniteNumber,
        })
    }
}

fn is_array_of_tables(items: &[Value]) -> bool {
    !items.is_empty() && items.iter().all(|item| matches!(item, Value::Object(_)))
}

fn value_kind(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

fn join_path(parent: &str, key: &str) -> String {
    if parent == "$" {
        key.to_string()
    } else {
        format!("{parent}.{key}")
    }
}

fn format_key(key: &str, path: &str, mode: ConvertMode) -> Result<String, ConvertError> {
    if key.is_empty() {
        return Err(ConvertError::Incompatible {
            path: path.to_string(),
            kind: IncompatibleKind::InvalidKey,
        });
    }
    let mut out = String::with_capacity(key.len() + 2);
    out.push('"');
    for ch in key.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if c.is_control() => {
                if mode == ConvertMode::Strict {
                    return Err(ConvertError::Incompatible {
                        path: path.to_string(),
                        kind: IncompatibleKind::InvalidKey,
                    });
                }
                let _ = write!(out, "\\u{:04X}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    Ok(out)
}

fn render_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04X}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_basic_types() {
        let input = r#"{"name":"示例","enabled":true,"count":3,"ratio":1.5,"empty":{},"list":[]}"#;
        let output = json_to_toml(input).unwrap();
        assert!(output.contains("\"name\" = \"示例\""));
        assert!(output.contains("\"enabled\" = true"));
        assert!(output.contains("\"count\" = 3"));
        assert!(output.contains("\"ratio\" = 1.5"));
        assert!(output.contains("\"empty\" = {}") || output.contains("[\"empty\"]"));
        assert!(output.contains("\"list\" = []"));
    }

    #[test]
    fn strict_mode_rejects_null() {
        let error = json_to_toml(r#"{"name":null}"#).unwrap_err();
        assert_eq!(
            error,
            ConvertError::Incompatible {
                path: "name".to_string(),
                kind: IncompatibleKind::Null,
            }
        );
    }

    #[test]
    fn compatible_mode_skips_null() {
        let output =
            json_to_toml_with_mode(r#"{"name":"a","missing":null}"#, ConvertMode::Compatible)
                .unwrap();
        assert!(output.contains("\"name\" = \"a\""));
        assert!(!output.contains("missing"));
    }

    #[test]
    fn rejects_non_object_root() {
        let error = json_to_toml("[1,2]").unwrap_err();
        assert!(error
            .to_string()
            .contains("top-level JSON value must be an object"));
    }

    #[test]
    fn rejects_out_of_range_integer() {
        let error = json_to_toml(r#"{"big":18446744073709551615}"#).unwrap_err();
        assert!(error
            .to_string()
            .contains("outside TOML's signed 64-bit range"));
    }
}
