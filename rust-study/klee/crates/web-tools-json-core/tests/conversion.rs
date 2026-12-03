use std::fs;
use std::path::PathBuf;

use serde_json::json;
use web_tools_json_core::{
    json_file_to_toml_file_with_mode, json_to_toml, json_to_toml_with_mode, value_to_toml,
    ConvertError, ConvertMode, IncompatibleKind,
};

fn temp_dir(name: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("web-tools-json-core-{name}-{nanos}"));
    fs::create_dir_all(&path).unwrap();
    path
}

#[test]
fn converts_nested_objects() {
    let output = json_to_toml(r#"{"database":{"host":"localhost","port":3306}}"#).unwrap();
    assert!(output.contains("[ \"database\" ]") || output.contains("[\"database\"]"));
    assert!(output.contains("\"host\" = \"localhost\""));
    assert!(output.contains("\"port\" = 3306"));
}

#[test]
fn converts_arrays_and_array_of_tables() {
    let output =
        json_to_toml(r#"{"tags":["a","中文"],"users":[{"name":"张三"},{"name":"李四"}]}"#).unwrap();
    assert!(output.contains("\"tags\" = [\"a\", \"中文\"]"));
    assert!(output.contains("[[ \"users\" ]]") || output.contains("[[\"users\"]]"));
    assert!(output.contains("\"name\" = \"张三\""));
    assert!(output.contains("\"name\" = \"李四\""));
}

#[test]
fn converts_special_and_escaped_characters() {
    let output = json_to_toml(
        r#"{"quote":"a\"b","slash":"a\\b","newline":"a\nb","tab":"a\tb","emoji":"😀"}"#,
    )
    .unwrap();
    assert!(output.contains(r#""quote" = "a\"b""#));
    assert!(output.contains(r#""slash" = "a\\b""#));
    assert!(output.contains(r#""newline" = "a\nb""#));
    assert!(output.contains(r#""tab" = "a\tb""#));
    assert!(output.contains("😀"));
}

#[test]
fn converts_booleans_integers_and_floats() {
    let output = json_to_toml(r#"{"bool":true,"int":42,"float":3.25,"whole":2.0}"#).unwrap();
    assert!(output.contains("\"bool\" = true"));
    assert!(output.contains("\"int\" = 42"));
    assert!(output.contains("\"float\" = 3.25"));
    assert!(output.contains("\"whole\" = 2.0"));
}

#[test]
fn converts_empty_objects_and_arrays() {
    let output = json_to_toml(r#"{"obj":{},"arr":[]}"#).unwrap();
    assert!(output.contains("\"obj\" = {}") || output.contains("[\"obj\"]"));
    assert!(output.contains("\"arr\" = []"));
}

#[test]
fn accepts_value_api() {
    let value = json!({"name": "张三", "enabled": true});
    let output = value_to_toml(&value).unwrap();
    assert!(output.contains("\"name\" = \"张三\""));
    assert!(output.contains("\"enabled\" = true"));
}

#[test]
fn rejects_invalid_json() {
    let error = json_to_toml("{not json").unwrap_err();
    assert!(matches!(error, ConvertError::InvalidJson(_)));
}

#[test]
fn rejects_null_in_strict_mode() {
    let error = json_to_toml(r#"{"a":null}"#).unwrap_err();
    assert_eq!(
        error,
        ConvertError::Incompatible {
            path: "a".into(),
            kind: IncompatibleKind::Null,
        }
    );
}

#[test]
fn compatible_mode_skips_null_entries() {
    let output =
        json_to_toml_with_mode(r#"{"a":1,"b":null,"c":[1,null]}"#, ConvertMode::Compatible)
            .unwrap();
    assert!(output.contains("\"a\" = 1"));
    assert!(!output.contains("\"b\""));
    assert!(output.contains("\"c\" = [1]"));
}

#[test]
fn rejects_unsupported_top_level_value() {
    let error = json_to_toml("null").unwrap_err();
    assert_eq!(
        error,
        ConvertError::Incompatible {
            path: "$".into(),
            kind: IncompatibleKind::TopLevelNotObject("null"),
        }
    );
}

#[test]
fn rejects_integer_outside_i64_range() {
    let error = json_to_toml(r#"{"big":18446744073709551615}"#).unwrap_err();
    assert!(matches!(
        error,
        ConvertError::Incompatible {
            kind: IncompatibleKind::IntegerOutOfRange(_),
            ..
        }
    ));
}

#[test]
fn rejects_empty_key() {
    let error = json_to_toml(r#"{"":1}"#).unwrap_err();
    assert!(matches!(
        error,
        ConvertError::Incompatible {
            kind: IncompatibleKind::InvalidKey,
            ..
        }
    ));
}

#[test]
fn converts_file_to_file() {
    let dir = temp_dir("file");
    let input = dir.join("input.json");
    let output = dir.join("nested/output.toml");
    fs::write(&input, r#"{"name":"文件"}"#).unwrap();
    json_file_to_toml_file_with_mode(&input, &output, ConvertMode::Strict).unwrap();
    let text = fs::read_to_string(&output).unwrap();
    assert!(text.contains("\"name\" = \"文件\""));
}
