//! SQLite 连接管理与初始化。

pub mod migrations;

use std::path::Path;

use rusqlite::Connection;

use crate::error::{AppError, AppResult};

/// 打开（或创建）数据库并设置基础 pragma。
pub fn open(path: &Path) -> AppResult<Connection> {
    let conn = Connection::open(path)?;
    // journal_mode 有返回值，必须用 query_row；WAL 提升崩溃安全性
    let _: String = conn.query_row("PRAGMA journal_mode = WAL", [], |r| r.get(0))?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    Ok(conn)
}

/// 启动时执行迁移并重建 FTS 索引（与原 Electron 版行为一致）。
pub fn init(conn: &mut Connection) -> AppResult<()> {
    migrations::run(conn)?;
    // FTS 外部内容表：迁移中数据先于触发器写入会缺行，迁移后重建索引
    for table in ["docs_fts", "tasks_fts"] {
        let _ = conn.execute(&format!("INSERT INTO {table}({table}) VALUES ('rebuild')"), []);
    }
    Ok(())
}

/// 确保至少存在一个知识库。
pub fn ensure_default_space(conn: &Connection) -> AppResult<()> {
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM spaces", [], |r| r.get(0))?;
    if count == 0 {
        conn.execute(
            "INSERT INTO spaces (name, icon, created_at) VALUES (?1, ?2, ?3)",
            rusqlite::params!["默认知识库", "📘", now_ms()],
        )?;
    }
    Ok(())
}

pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// 目录总大小（不存在按 0）。
pub fn dir_size(dir: &Path) -> i64 {
    let mut total = 0i64;
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    for entry in entries.flatten() {
        let full = entry.path();
        if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            total += dir_size(&full);
        } else {
            total += entry.metadata().map(|m| m.len() as i64).unwrap_or(0);
        }
    }
    total
}

/// 数据库文件大小（含 WAL/SHM）。
pub fn db_file_size(path: &Path) -> i64 {
    let mut total = path.metadata().map(|m| m.len() as i64).unwrap_or(0);
    for suffix in ["-wal", "-shm"] {
        let p = std::path::PathBuf::from(format!("{}{}", path.display(), suffix));
        total += p.metadata().map(|m| m.len() as i64).unwrap_or(0);
    }
    total
}

/// 供迁移失败等场景使用。
pub fn map_db(e: rusqlite::Error) -> AppError {
    AppError::Db(e)
}
