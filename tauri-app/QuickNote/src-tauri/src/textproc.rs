//! 文本处理：Base64 / URL / HEX / MD5 / SHA1 / SHA256。
use base64::{engine::general_purpose::STANDARD, Engine as _};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextOp {
    Base64Encode,
    Base64Decode,
    UrlEncode,
    UrlDecode,
    HexEncode,
    HexDecode,
    Md5,
    Sha1,
    Sha256,
}

impl TextOp {
    pub fn from_str(s: &str) -> Option<Self> {
        Some(match s {
            "base64Encode" => Self::Base64Encode,
            "base64Decode" => Self::Base64Decode,
            "urlEncode" => Self::UrlEncode,
            "urlDecode" => Self::UrlDecode,
            "hexEncode" => Self::HexEncode,
            "hexDecode" => Self::HexDecode,
            "md5" => Self::Md5,
            "sha1" => Self::Sha1,
            "sha256" => Self::Sha256,
            _ => return None,
        })
    }
}

pub fn process(text: &str, op: TextOp) -> String {
    let result: Result<String, String> = match op {
        TextOp::Base64Encode => Ok(STANDARD.encode(text.as_bytes())),
        TextOp::Base64Decode => STANDARD
            .decode(text.as_bytes())
            .map_err(|e| e.to_string())
            .and_then(|b| String::from_utf8(b).map_err(|e| e.to_string())),
        TextOp::UrlEncode => Ok(url_encode(text.as_bytes())),
        TextOp::UrlDecode => url_decode(text).map_err(|e| e.to_string()),
        TextOp::HexEncode => Ok(text.as_bytes().iter().map(|b| format!("{b:02X}")).collect()),
        TextOp::HexDecode => hex_decode(text).map_err(|e| e.to_string()),
        TextOp::Md5 => {
            use md5::Digest;
            let d = md5::Md5::digest(text.as_bytes());
            Ok(d.iter().map(|b| format!("{b:02x}")).collect())
        }
        TextOp::Sha1 => {
            use sha1::Digest;
            let d = sha1::Sha1::digest(text.as_bytes());
            Ok(d.iter().map(|b| format!("{b:02x}")).collect())
        }
        TextOp::Sha256 => {
            use sha2::Digest;
            let d = sha2::Sha256::digest(text.as_bytes());
            Ok(d.iter().map(|b| format!("{b:02x}")).collect())
        }
    };
    match result {
        Ok(v) => v,
        Err(e) => format!("错误: {e}"),
    }
}

fn url_encode(bytes: &[u8]) -> String {
    let mut out = String::new();
    for &b in bytes {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn url_decode(s: &str) -> Result<String, String> {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' => {
                if i + 2 >= bytes.len() { return Err("URL 编码不完整".into()); }
                let h = hex_val(bytes[i + 1]).ok_or("无效十六进制")?;
                let l = hex_val(bytes[i + 2]).ok_or("无效十六进制")?;
                out.push(h * 16 + l);
                i += 3;
            }
            b'+' => { out.push(b' '); i += 1; }
            b => { out.push(b); i += 1; }
        }
    }
    String::from_utf8(out).map_err(|e| e.to_string())
}

fn hex_decode(s: &str) -> Result<String, String> {
    let cleaned: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    if cleaned.len() % 2 != 0 { return Err("十六进制长度必须为偶数".into()); }
    let bytes = cleaned.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let h = hex_val(bytes[i]).ok_or("无效十六进制")?;
        let l = hex_val(bytes[i + 1]).ok_or("无效十六进制")?;
        out.push(h * 16 + l);
        i += 2;
    }
    String::from_utf8(out).map_err(|e| e.to_string())
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}
