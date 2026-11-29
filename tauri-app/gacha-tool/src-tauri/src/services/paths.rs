//! services/paths.rs —— 对应 Go services/paths.go + paths_windows.go。
//! 数据根目录：用户文档目录下的 GachaTool（与 Electron/Wails 版一致）。

use crate::services::constants::DATA_FOLDER;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

static DATA_ROOT_OVERRIDE: Mutex<Option<PathBuf>> = Mutex::new(None);

/** Windows：经 Known Folder API 取"文档"目录（与 Electron app.getPath('documents') 一致） */
fn documents_dir() -> PathBuf {
    dirs::document_dir().unwrap_or_else(|| {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        home.join("Documents")
    })
}

/** 用户文档目录下的 GachaTool 根目录 */
pub fn data_root() -> PathBuf {
    if let Ok(guard) = DATA_ROOT_OVERRIDE.lock() {
        if let Some(p) = guard.as_ref() {
            return p.clone();
        }
    }
    documents_dir().join(DATA_FOLDER)
}

/// 测试/特殊场景覆盖数据根目录（与 Go 版 API 对齐保留）
#[allow(dead_code)]
pub fn set_data_root_override(path: PathBuf) {
    *DATA_ROOT_OVERRIDE.lock().unwrap() = Some(path);
}

/** 应用数据根目录（与 DataRoot 相同） */
pub fn app_root() -> PathBuf {
    data_root()
}

pub fn sub_path(segments: &[&str]) -> PathBuf {
    let mut p = app_root();
    for s in segments {
        p.push(s);
    }
    p
}

pub fn config_path() -> PathBuf {
    data_root().join("config.toml")
}
pub fn database_path() -> PathBuf {
    sub_path(&["GachaRecords", "wave_gacha.db"])
}
pub fn demo_database_path() -> PathBuf {
    sub_path(&["SqliteDemo", "sqlite_demo.db"])
}
pub fn link_dir() -> PathBuf {
    sub_path(&["GachaLinks"])
}
pub fn records_dir() -> PathBuf {
    sub_path(&["GachaRecords"])
}
pub fn backup_dir() -> PathBuf {
    sub_path(&["GachaRecords", "Backup"])
}
pub fn posts_dir() -> PathBuf {
    sub_path(&["Posts"])
}
pub fn background_dir() -> PathBuf {
    sub_path(&["Background"])
}
pub fn video_cache_dir() -> PathBuf {
    sub_path(&["VideoCache"])
}
pub fn logs_dir() -> PathBuf {
    data_root().join("Logs")
}
pub fn panic_dir() -> PathBuf {
    data_root().join("Panic")
}
pub fn depends_dir() -> PathBuf {
    sub_path(&["Depends"])
}
pub fn tmp_dir() -> PathBuf {
    sub_path(&["tmp"])
}
pub fn tajiduo_dir() -> PathBuf {
    sub_path(&["Tajiduo"])
}
pub fn updates_dir() -> PathBuf {
    sub_path(&["Updates"])
}

/** 确保应用所需目录全部存在 */
pub fn ensure_directories() {
    let dirs = [
        data_root(),
        app_root(),
        link_dir(),
        records_dir(),
        backup_dir(),
        posts_dir(),
        background_dir(),
        video_cache_dir(),
        logs_dir(),
        panic_dir(),
        depends_dir(),
        tmp_dir(),
        sub_path(&["SqliteDemo"]),
        tajiduo_dir(),
    ];
    for dir in dirs {
        if !dir.exists() {
            let _ = std::fs::create_dir_all(&dir);
        }
    }
}

fn norm_path(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/").to_lowercase()
}

/** 校验目标路径是否位于授权数据目录内 */
pub fn is_within_data_root(target: &Path) -> bool {
    norm_path(target).starts_with(&norm_path(&data_root()))
}

/** 游戏日志路径：从游戏可执行文件或目录推导 */
pub fn game_log_path(game_path: &str) -> PathBuf {
    let p = Path::new(game_path);
    if game_path.to_lowercase().ends_with(".exe") {
        p.parent().unwrap_or(p).join(CLIENT_LOG_RELATIVE)
    } else {
        p.join(CLIENT_LOG_RELATIVE)
    }
}

use crate::services::constants::CLIENT_LOG_RELATIVE;
