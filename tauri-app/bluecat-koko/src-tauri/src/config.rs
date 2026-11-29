use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

/// 应用配置。保存在系统应用配置目录，避免依赖安装目录写权限。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppConfig {
    pub name: String,
    pub tray_title: String,
    pub version: String,
    pub description: String,
    pub download_path: String,
    pub repository_url: String,
    pub cookies: Vec<String>,
    pub always_on_top: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            name: "BlueCatKoKo".into(),
            tray_title: "BlueCatKoKo 视频解析下载器".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            description: "抖音 / 快手短视频解析与无水印下载".into(),
            download_path: String::new(),
            repository_url: "https://github.com/K12f/BlueCatKoKo".into(),
            cookies: Vec::new(),
            always_on_top: false,
        }
    }
}

fn config_file(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|e| format!("无法获取应用配置目录: {e}"))?;
    Ok(dir.join("config.json"))
}

fn default_download_path(app: &AppHandle) -> String {
    app.path()
        .download_dir()
        .map(|dir| dir.join("BlueCatKoKo").to_string_lossy().to_string())
        .unwrap_or_default()
}

impl AppConfig {
    /// 读取配置；文件不存在或解析失败时回退到默认值。
    pub fn load(app: &AppHandle) -> Self {
        let Ok(file) = config_file(app) else {
            return Self::default();
        };
        match std::fs::read_to_string(&file) {
            Ok(text) => match serde_json::from_str::<AppConfig>(&text) {
                Ok(mut config) => {
                    if config.download_path.trim().is_empty() {
                        config.download_path = default_download_path(app);
                    }
                    config
                }
                Err(e) => {
                    log::warn!("配置文件解析失败，使用默认配置: {e}");
                    Self::default()
                }
            },
            Err(_) => Self::default(),
        }
    }

    pub fn save(app: &AppHandle, config: &AppConfig) -> Result<(), String> {
        let file = config_file(app)?;
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("创建配置目录失败: {e}"))?;
        }
        let json = serde_json::to_string_pretty(config).map_err(|e| format!("序列化配置失败: {e}"))?;
        std::fs::write(&file, json).map_err(|e| format!("写入配置失败: {e}"))?;
        Ok(())
    }
}
