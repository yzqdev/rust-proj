//! SQL 格式化/校验的 WASM 导出，供前端直接调用。
//!
//! 前端 JS 没有等价能力：多方言 SQL 解析器与带行列位置的语法错误
//! 依赖 sqlparser 的完整词法/语法实现，WASM 是最直接的复用方式。

use wasm_bindgen::prelude::*;

use web_tools_sql_core::{format_sql, validate_sql, SqlDialect, SqlToolsError};

fn to_js_error(err: SqlToolsError) -> JsValue {
    JsValue::from_str(&err.to_string())
}

/// 初始化 WASM 模块（安装 panic hook），可在调用其他函数前显式执行。
#[wasm_bindgen(js_name = init)]
pub fn init() {
    console_error_panic_hook::set_once();
}

/// 格式化 SQL。
///
/// * `dialect`：`generic` / `ansi` / `mysql` / `postgresql` / `sqlite`（大小写不敏感）
/// * `indent_spaces`：缩进空格数，最小 1
/// * `uppercase_keywords`：是否把关键字转大写
///
/// 语法错误时抛出异常，错误信息包含行列位置。
#[wasm_bindgen(js_name = formatSql)]
pub fn format_sql_js(
    input: &str,
    dialect: &str,
    indent_spaces: usize,
    uppercase_keywords: bool,
) -> Result<String, JsValue> {
    console_error_panic_hook::set_once();
    let dialect = SqlDialect::parse(dialect).map_err(to_js_error)?;
    format_sql(input, dialect, indent_spaces, uppercase_keywords).map_err(to_js_error)
}

/// 校验 SQL 语法，返回语句数量；语法错误时抛出带行列位置的异常。
#[wasm_bindgen(js_name = validateSql)]
pub fn validate_sql_js(input: &str, dialect: &str) -> Result<usize, JsValue> {
    console_error_panic_hook::set_once();
    let dialect = SqlDialect::parse(dialect).map_err(to_js_error)?;
    validate_sql(input, dialect).map_err(to_js_error)
}
