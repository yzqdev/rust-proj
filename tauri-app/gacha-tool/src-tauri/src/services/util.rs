//! services/util.rs —— 对应 Go services/util.go。

use crate::services::paths::game_log_path;
use crate::services::types::CheckResult;

/// 校验 URL 协议是否允许外部打开（http/https/ms-settings）
pub fn is_safe_external_url(u: &str) -> bool {
    u.len() > 8
        && (u.to_lowercase().starts_with("http://")
            || u.to_lowercase().starts_with("https://")
            || u.to_lowercase().starts_with("ms-settings:"))
}

/// 官方抽卡记录页 URL 校验（仅允许 aki-game.com 的 https 链接；ipc 内联实现，保留对齐）
#[allow(dead_code)]
pub fn is_official_gacha_url(u: &str) -> bool {
    u.to_lowercase().starts_with("https://") && u.to_lowercase().contains("aki-game.com")
}

/// 检查游戏路径有效性
pub fn check_game_path(path: &str) -> CheckResult {
    let log_file = game_log_path(path);
    if log_file.exists() {
        return CheckResult {
            ok: true,
            message: "游戏路径有效，已找到抽卡日志目录".into(),
        };
    }
    CheckResult {
        ok: false,
        message: "未找到游戏日志文件".into(),
    }
}

/// 文件对话框选项（ipc 层直接解析 payload；保留对齐 Go API）
#[allow(dead_code)]
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct FileDialogOptions {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub default_name: String,
    #[serde(default)]
    pub filters: Vec<FileFilter>,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct FileFilter {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub extensions: Vec<String>,
}
