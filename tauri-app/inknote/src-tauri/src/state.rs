//! 应用状态：数据库连接、数据目录路径与设置缓存。

use std::path::PathBuf;
use std::sync::Mutex;

use rusqlite::Connection;

use crate::models::AppSettings;

/// 数据目录布局（对应原 Electron 的 userData 目录）：
/// data.db(+wal/-shm)、attachments/、backups/、settings.json、search-history.json
#[derive(Debug, Clone)]
pub struct AppPaths {
    pub data_dir: PathBuf,
    pub db_path: PathBuf,
    pub attachments_dir: PathBuf,
    pub backups_dir: PathBuf,
    pub settings_path: PathBuf,
    pub history_path: PathBuf,
}

impl AppPaths {
    pub fn new(data_dir: PathBuf) -> std::io::Result<Self> {
        for dir in [&data_dir, &data_dir.join("attachments"), &data_dir.join("backups")] {
            std::fs::create_dir_all(dir)?;
        }
        let db_path = data_dir.join("data.db");
        let attachments_dir = data_dir.join("attachments");
        let backups_dir = data_dir.join("backups");
        let settings_path = data_dir.join("settings.json");
        let history_path = data_dir.join("search-history.json");
        Ok(Self {
            data_dir,
            db_path,
            attachments_dir,
            backups_dir,
            settings_path,
            history_path,
        })
    }
}

pub struct AppState {
    pub db: Mutex<Connection>,
    pub paths: AppPaths,
    pub settings: Mutex<AppSettings>,
    /// 当前 WebView 缩放系数（菜单缩放与前端缩放命令共用）。
    pub zoom: Mutex<f64>,
}
