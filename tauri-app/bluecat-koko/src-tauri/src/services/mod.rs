pub mod douyin;
pub mod download;
pub mod kuai_shou;

use std::sync::atomic::AtomicBool;
use std::time::Duration;

/// 全局运行态：共享带 Cookie 的 HTTP 客户端（抖音解析需要复用 ttwid Cookie）与取消标记。
pub struct AppState {
    pub http: reqwest::Client,
    pub cancel: AtomicBool,
}

impl AppState {
    pub fn new() -> Self {
        let http = reqwest::Client::builder()
            .cookie_store(true)
            .timeout(Duration::from_secs(120))
            .redirect(reqwest::redirect::Policy::limited(10))
            .build()
            .expect("构建 HTTP 客户端失败");
        Self {
            http,
            cancel: AtomicBool::new(false),
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

pub const MOBILE_UA: &str =
    "Mozilla/5.0 (Linux; Android 8.0.0; SM-G955U Build/R16NW) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/116.0.0.0 Mobile Safari/537.36";

pub const DESKTOP_UA: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/142.0.0.0 Safari/537.36";

/// 判断链接平台：返回 "douyin" / "kuaiShou"。
pub fn detect_platform(input: &str) -> Option<&'static str> {
    let lower = input.to_lowercase();
    if lower.contains("douyin") || lower.contains("iesdouyin") {
        Some("douyin")
    } else if lower.contains("kuaishou") || lower.contains("gifshow") || lower.contains("chenzhongtech")
    {
        Some("kuaiShou")
    } else {
        None
    }
}
