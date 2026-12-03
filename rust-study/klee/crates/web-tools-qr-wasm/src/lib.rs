//! 二维码生成/识别的 WASM 导出。
//!
//! 浏览器端本地完成：生成不依赖网络服务，识别对上传图片全部在本地解码。

use wasm_bindgen::prelude::*;

use web_tools_qr_core::{
    decode_image, generate_png_base64, generate_svg, parse_ec_level, QrToolsError,
};

fn to_js_error(err: QrToolsError) -> JsValue {
    JsValue::from_str(&err.to_string())
}

/// 初始化 WASM 模块（安装 panic hook），可在调用其他函数前显式执行。
#[wasm_bindgen(js_name = init)]
pub fn init() {
    console_error_panic_hook::set_once();
}

/// 生成二维码 SVG 字符串。
///
/// * `level`：纠错等级 `L` / `M` / `Q` / `H`（缺省 M）
///
/// 编码失败时抛出异常。
#[wasm_bindgen(js_name = generateQrSvg)]
pub fn generate_qr_svg(text: &str, level: &str) -> Result<String, JsValue> {
    console_error_panic_hook::set_once();
    let level = parse_ec_level(level).map_err(to_js_error)?;
    generate_svg(text, level).map_err(to_js_error)
}

/// 生成二维码 PNG 的 base64 字符串（不含 `data:image/png;base64,` 前缀）。
///
/// * `level`：纠错等级 `L` / `M` / `Q` / `H`
/// * `size_px`：图片最小边长（像素），最小 1
#[wasm_bindgen(js_name = generateQrPngBase64)]
pub fn generate_qr_png_base64(text: &str, level: &str, size_px: u32) -> Result<String, JsValue> {
    console_error_panic_hook::set_once();
    let level = parse_ec_level(level).map_err(to_js_error)?;
    generate_png_base64(text, level, size_px).map_err(to_js_error)
}

/// 从图片字节流（PNG/JPEG/BMP/GIF）中识别二维码，返回文本数组。
///
/// 图片中无二维码、格式不支持或解码失败时抛出异常。
#[wasm_bindgen(js_name = decodeQr)]
pub fn decode_qr(bytes: &[u8]) -> Result<Vec<String>, JsValue> {
    console_error_panic_hook::set_once();
    decode_image(bytes).map_err(to_js_error)
}
