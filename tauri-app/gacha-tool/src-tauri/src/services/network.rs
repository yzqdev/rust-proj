//! services/network.rs —— 对应 Go services/network.go。
//! reqwest blocking 客户端（在 spawn_blocking 中调用）+ 手动 gzip/deflate 解压。

use std::collections::HashMap;
use std::io::Read;
use std::sync::LazyLock;
use std::time::Duration;

/// API 客户端（30s 超时，与 Go 一致）
static HTTP_CLIENT: LazyLock<reqwest::blocking::Client> = LazyLock::new(|| {
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .expect("build http client")
});

/// 下载客户端（不设超时，文件可能很大）
static DOWNLOAD_CLIENT: LazyLock<reqwest::blocking::Client> = LazyLock::new(|| {
    reqwest::blocking::Client::builder().build().expect("build download client")
});

pub fn base_headers() -> Vec<(String, String)> {
    vec![
        ("User-Agent".into(), "GachaTool/1.0.0".into()),
        ("Accept".into(), "application/json, text/plain, */*".into()),
    ]
}

/** POST JSON（gacha 接口） */
pub fn post_json<T: serde::de::DeserializeOwned>(
    url: &str,
    payload: &serde_json::Value,
) -> Result<T, String> {
    let mut req = HTTP_CLIENT
        .post(url)
        .header("Content-Type", "application/json");
    for (k, v) in base_headers() {
        req = req.header(&k, &v);
    }
    let req = req.body(serde_json::to_vec(payload).map_err(|e| e.to_string())?);
    do_json(req)
}

/** POST 表单（库洛公告接口要求） */
pub fn post_form<T: serde::de::DeserializeOwned>(
    url: &str,
    form: &HashMap<String, String>,
    headers: &HashMap<String, String>,
) -> Result<T, String> {
    let mut req = HTTP_CLIENT
        .post(url)
        .header("Content-Type", "application/x-www-form-urlencoded; charset=utf-8");
    for (k, v) in base_headers() {
        req = req.header(&k, &v);
    }
    for (k, v) in headers {
        req = req.header(k, v);
    }
    // Go url.Values.Encode 按键名字典序排序，此处保持一致
    let mut encoded: Vec<String> = form
        .iter()
        .map(|(k, v)| format!("{}={}", urlencode(k), urlencode(v)))
        .collect();
    encoded.sort();
    let req = req.body(encoded.join("&"));
    do_json(req)
}

/** GET JSON */
pub fn get_json<T: serde::de::DeserializeOwned>(
    url: &str,
    headers: &HashMap<String, String>,
) -> Result<T, String> {
    let mut req = HTTP_CLIENT.get(url);
    for (k, v) in base_headers() {
        req = req.header(&k, &v);
    }
    for (k, v) in headers {
        req = req.header(k, v);
    }
    do_json(req)
}

fn urlencode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'*' => {
                out.push(*b as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// 请求 → 解压 → 解析 JSON（处理 gzip/deflate 压缩响应；与 Go decodeBody 一致）
fn do_json<T: serde::de::DeserializeOwned>(req: reqwest::blocking::RequestBuilder) -> Result<T, String> {
    let resp = req.send().map_err(|e| e.to_string())?;
    let encoding = resp
        .headers()
        .get("Content-Encoding")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_lowercase();
    let data = resp.bytes().map_err(|e| e.to_string())?;
    let data = decode_body(&encoding, &data);
    serde_json::from_slice(&data).map_err(|e| format!("响应不是有效 JSON: {e}"))
}

fn decode_body(encoding: &str, data: &[u8]) -> Vec<u8> {
    match encoding {
        "gzip" => {
            let mut gz = flate2::read::GzDecoder::new(data);
            let mut out = Vec::new();
            if gz.read_to_end(&mut out).is_err() {
                out.clear();
                out.extend_from_slice(data);
            }
            out
        }
        "deflate" => {
            // zlib/deflate：先按 raw flate 尝试，失败再按 gzip 尝试，最后原样返回
            let mut fr = flate2::read::DeflateDecoder::new(data);
            let mut out = Vec::new();
            if fr.read_to_end(&mut out).is_ok() {
                return out;
            }
            let mut gz = flate2::read::GzDecoder::new(data);
            let mut gz_out = Vec::new();
            if gz.read_to_end(&mut gz_out).is_ok() {
                return gz_out;
            }
            data.to_vec()
        }
        _ => data.to_vec(),
    }
}

/** 带进度的文件下载 */
pub fn download_file(
    url: &str,
    target: &std::path::Path,
    on_progress: &dyn Fn(i64, i64),
) -> Result<String, String> {
    let mut req = DOWNLOAD_CLIENT.get(url);
    for (k, v) in base_headers() {
        req = req.header(&k, &v);
    }
    let mut resp = req.send().map_err(|e| e.to_string())?;
    let total = resp.content_length().unwrap_or(0) as i64;
    let mut current: i64 = 0;
    let mut out = std::fs::File::create(target).map_err(|e| e.to_string())?;
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = resp.read(&mut buf).map_err(|e| e.to_string())?;
        if n > 0 {
            current += n as i64;
            use std::io::Write;
            out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
            on_progress(current, total);
        }
        if n == 0 {
            break;
        }
    }
    Ok(target.to_string_lossy().into_owned())
}
