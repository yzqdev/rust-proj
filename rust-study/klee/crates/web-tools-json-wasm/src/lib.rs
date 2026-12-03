use wasm_bindgen::prelude::*;
use web_tools_json_core::{json_to_toml_with_mode, ConvertMode};

#[wasm_bindgen(start)]
pub fn init_panic_hook() {
    console_error_panic_hook::set_once();
}

/// Initialize the WASM module.
///
/// Generated ES modules export this function; call it once before conversion.
#[wasm_bindgen(js_name = init)]
pub fn init() {
    init_panic_hook();
}

/// Convert a JSON string into a TOML string.
///
/// This function calls the same core implementation used by the native API and
/// CLI. Strict mode is used by default.
#[wasm_bindgen(js_name = jsonToToml)]
pub fn json_to_toml(input: &str) -> Result<String, JsValue> {
    convert(input, ConvertMode::Strict)
}

/// Convert JSON into TOML, skipping `null` entries instead of failing.
///
/// Compatible mode can lose data because TOML has no null type.
#[wasm_bindgen(js_name = jsonToTomlCompatible)]
pub fn json_to_toml_compatible(input: &str) -> Result<String, JsValue> {
    convert(input, ConvertMode::Compatible)
}

fn convert(input: &str, mode: ConvertMode) -> Result<String, JsValue> {
    json_to_toml_with_mode(input, mode).map_err(|error| JsValue::from_str(&error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delegates_to_core() {
        assert!(json_to_toml(r#"{"a":1}"#).unwrap().contains("\"a\" = 1"));
        assert!(json_to_toml_compatible(r#"{"a":null}"#).unwrap().is_empty());
    }
}
