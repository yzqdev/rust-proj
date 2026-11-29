//! services/updater.rs —— 对应 Go services/updater.go。
//! GitHub Releases 检查 / 下载 / 安装 + Windows 字体检测。

use crate::services::hub;
use crate::services::network::{download_file, get_json};
use crate::services::paths::updates_dir;
use std::collections::HashMap;

/// 检测 Segoe Fluent Icons 是否已安装
pub fn is_fluent_icon_font_installed() -> bool {
    let font_dir = std::path::Path::new(r"C:\Windows\Fonts");
    let Ok(entries) = std::fs::read_dir(font_dir) else {
        return false;
    };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_lowercase();
        if name.contains("segfluent") || name.contains("segoefluent") {
            return true;
        }
    }
    false
}

/// 打开系统字体设置作为安装指引
pub fn open_font_settings() {
    hub::open_url("ms-settings:fonts");
}

#[derive(serde::Deserialize, Default)]
struct GithubRelease {
    #[serde(default)]
    tag_name: String,
    #[serde(default)]
    body: String,
    #[serde(default, rename = "published_at")]
    published: String,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

#[derive(serde::Deserialize, Default)]
struct GithubAsset {
    #[serde(default)]
    name: String,
    #[serde(default, rename = "browser_download_url")]
    browser_download_url: String,
}

/// 检查 GitHub Releases 最新版本；无可用安装包返回 None
pub fn check_update() -> Option<crate::services::types::UpdateInfo> {
    let mut headers = HashMap::new();
    headers.insert("Accept".to_string(), "application/vnd.github+json".to_string());
    headers.insert("User-Agent".to_string(), "GachaTool".to_string());
    let release: GithubRelease = match get_json(crate::services::constants::GITHUB_API, &headers) {
        Ok(r) => r,
        Err(e) => {
            crate::log_warnf!("updater", "检查更新失败: {e}");
            return None;
        }
    };
    let mut download_url = String::new();
    for a in &release.assets {
        if a.name.ends_with(".exe") && a.name.contains("Setup") {
            download_url = a.browser_download_url.clone();
            break;
        }
    }
    if download_url.is_empty() {
        for a in &release.assets {
            if a.name.ends_with(".exe") {
                download_url = a.browser_download_url.clone();
                break;
            }
        }
    }
    if download_url.is_empty() {
        return None;
    }
    let mut version = release.tag_name.trim_start_matches('v').to_string();
    version = version.trim_start_matches('V').to_string();
    Some(crate::services::types::UpdateInfo {
        version,
        notes: release.body,
        download_url,
        published_at: release.published,
    })
}

/// 下载更新包到 Updates 目录（带进度）
pub fn download_update(url: &str, on_progress: &dyn Fn(i64, i64)) -> Result<String, String> {
    let _ = std::fs::create_dir_all(updates_dir());
    let target = updates_dir().join("GachaTool-Setup.exe");
    download_file(url, &target, on_progress)
}

/// 运行安装包
pub fn install_update(file_path: &str) -> Result<(), String> {
    if !std::path::Path::new(file_path).exists() {
        return Err("安装包不存在".into());
    }
    hub::open_path(file_path);
    Ok(())
}
