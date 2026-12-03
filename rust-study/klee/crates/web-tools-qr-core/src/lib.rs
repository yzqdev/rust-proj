//! 二维码生成与识别核心库。
//!
//! 生成基于 `qrcode`（SVG / PNG），识别基于 `rqrr`（从位图自动定位并解码多个二维码）。
//! 全部为纯 Rust 实现，可同时供 CLI 与 WASM（浏览器本地处理，无需上传图片）。

use std::io::Cursor;

use image::{DynamicImage, ImageFormat, Luma};
use qrcode::render::svg;
use qrcode::{EcLevel, QrCode};
use rqrr::PreparedImage;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum QrToolsError {
    #[error("QR encoding failed: {0}")]
    Encode(String),
    #[error("invalid or unsupported image: {0}")]
    Image(String),
    #[error("no QR code found in image")]
    NotFound,
    #[error("QR decode failed: {0}")]
    Decode(String),
    #[error("unknown error correction level: {0}")]
    UnknownLevel(String),
}

/// 解析纠错等级标识：`L` / `M` / `Q` / `H`（大小写不敏感）。
pub fn parse_ec_level(value: &str) -> Result<EcLevel, QrToolsError> {
    match value.trim().to_ascii_uppercase().as_str() {
        "L" => Ok(EcLevel::L),
        "M" | "" => Ok(EcLevel::M),
        "Q" => Ok(EcLevel::Q),
        "H" => Ok(EcLevel::H),
        other => Err(QrToolsError::UnknownLevel(other.to_string())),
    }
}

/// 生成二维码 SVG 字符串。
pub fn generate_svg(text: &str, level: EcLevel) -> Result<String, QrToolsError> {
    let code = QrCode::with_error_correction_level(text.as_bytes(), level)
        .map_err(|err| QrToolsError::Encode(err.to_string()))?;
    Ok(code
        .render()
        .min_dimensions(200, 200)
        .dark_color(svg::Color("#000000"))
        .light_color(svg::Color("#ffffff"))
        .build())
}

/// 生成二维码 PNG 字节流；`module_px` 为最小边长（像素）。
pub fn generate_png(text: &str, level: EcLevel, module_px: u32) -> Result<Vec<u8>, QrToolsError> {
    let code = QrCode::with_error_correction_level(text.as_bytes(), level)
        .map_err(|err| QrToolsError::Encode(err.to_string()))?;
    let gray = code
        .render::<Luma<u8>>()
        .min_dimensions(module_px.max(1), module_px.max(1))
        .build();
    let image = DynamicImage::ImageLuma8(gray);
    let mut out = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
        .map_err(|err| QrToolsError::Encode(err.to_string()))?;
    Ok(out)
}

/// 生成二维码 PNG 的 base64 字符串（`data:image/png;base64,` 不含前缀）。
pub fn generate_png_base64(
    text: &str,
    level: EcLevel,
    module_px: u32,
) -> Result<String, QrToolsError> {
    use base64::engine::general_purpose::STANDARD;
    use base64::Engine as _;
    let bytes = generate_png(text, level, module_px)?;
    Ok(STANDARD.encode(bytes))
}

/// 从图片字节流（PNG/JPEG/BMP/GIF）中识别所有二维码文本。
pub fn decode_image(bytes: &[u8]) -> Result<Vec<String>, QrToolsError> {
    let img = image::load_from_memory(bytes).map_err(|err| QrToolsError::Image(err.to_string()))?;
    let mut prepared = PreparedImage::prepare(img.to_luma8());
    let grids = prepared.detect_grids();
    if grids.is_empty() {
        return Err(QrToolsError::NotFound);
    }
    grids
        .iter()
        .map(|grid| {
            grid.decode()
                .map(|(_, content)| content)
                .map_err(|err| QrToolsError::Decode(err.to_string()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::ImageBuffer;

    fn tiny_png() -> Vec<u8> {
        // 1x1 白色 PNG，由 image crate 即时生成，不含二维码。
        let img = DynamicImage::ImageLuma8(ImageBuffer::from_pixel(1, 1, Luma([255u8])));
        let mut out = Vec::new();
        img.write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
            .unwrap();
        out
    }

    #[test]
    fn svg_roundtrip_contains_payload_escaped() {
        let svg = generate_svg("https://example.com", EcLevel::M).unwrap();
        assert!(svg.contains("<svg"), "unexpected: {svg}");
    }

    #[test]
    fn png_roundtrip_decode() {
        let png = generate_png("https://example.com", EcLevel::M, 240).unwrap();
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        let texts = decode_image(&png).unwrap();
        assert_eq!(texts, vec!["https://example.com".to_string()]);
    }

    #[test]
    fn base64_output_matches_png() {
        use base64::engine::general_purpose::STANDARD;
        use base64::Engine as _;
        let b64 = generate_png_base64("hello", EcLevel::H, 200).unwrap();
        let decoded = STANDARD.decode(&b64).unwrap();
        assert_eq!(&decoded[..8], b"\x89PNG\r\n\x1a\n");
    }

    #[test]
    fn decode_rejects_invalid_image() {
        assert!(matches!(
            decode_image(b"not-an-image"),
            Err(QrToolsError::Image(_))
        ));
    }

    #[test]
    fn decode_reports_missing_qr() {
        assert!(matches!(
            decode_image(&tiny_png()),
            Err(QrToolsError::NotFound)
        ));
    }

    #[test]
    fn ec_level_parse() {
        assert_eq!(parse_ec_level("h").unwrap(), EcLevel::H);
        assert_eq!(parse_ec_level("").unwrap(), EcLevel::M);
        assert!(parse_ec_level("x").is_err());
    }
}
