//! 备份与恢复：数据库文件 + 附件目录一致快照。

use std::path::Path;

use chrono::{Datelike, Timelike, TimeZone};
use rusqlite::Connection;

use crate::db::dir_size;
use crate::error::{AppError, AppResult};
use crate::models::BackupInfo;

/// 备份 = 数据库文件（含 WAL/SHM）+ attachments 目录，保证两者一致。
pub fn create_backup(db_path: &Path, attachments_dir: &Path, backups_dir: &Path) -> AppResult<String> {
    let now = chrono::Local::now();
    let name = format!(
        "backup-{}{:02}{:02}-{:02}{:02}{:02}",
        now.year(),
        now.month(),
        now.day(),
        now.hour(),
        now.minute(),
        now.second()
    );
    let dir = backups_dir.join(&name);
    std::fs::create_dir_all(&dir)?;

    // 数据库 + WAL + SHM 一起复制，保证一致性
    for suffix in ["", "-wal", "-shm"] {
        let src = std::path::PathBuf::from(format!("{}{}", db_path.display(), suffix));
        if src.exists() {
            std::fs::copy(&src, dir.join(format!("data.db{suffix}")))?;
        }
    }
    copy_dir(attachments_dir, &dir.join("attachments"))?;
    Ok(name)
}

fn copy_dir(src: &Path, dest: &Path) -> AppResult<()> {
    if !src.exists() {
        std::fs::create_dir_all(dest)?;
        return Ok(());
    }
    std::fs::create_dir_all(dest)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let s = entry.path();
        let d = dest.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&s, &d)?;
        } else {
            std::fs::copy(&s, &d)?;
        }
    }
    Ok(())
}

pub fn list_backups(backups_dir: &Path) -> AppResult<Vec<BackupInfo>> {
    let mut names: Vec<String> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(backups_dir) {
        for entry in entries.flatten() {
            if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                if let Some(name) = entry.file_name().to_str() {
                    if name.starts_with("backup-") {
                        names.push(name.to_string());
                    }
                }
            }
        }
    }
    names.sort();
    names.reverse();
    Ok(names
        .into_iter()
        .map(|name| {
            let created_at = parse_backup_time(&name);
            let size = dir_size(&backups_dir.join(&name));
            BackupInfo { name, created_at, size }
        })
        .collect())
}

fn parse_backup_time(name: &str) -> i64 {
    let bytes = name.as_bytes();
    // backup-YYYYMMDD-HHMMSS
    if bytes.len() < 19 || !bytes.starts_with(b"backup-") {
        return 0;
    }
    let num = |start: usize, len: usize| -> Option<i64> {
        std::str::from_utf8(&bytes[start..start + len]).ok()?.parse::<i64>().ok()
    };
    let (Some(y), Some(mo), Some(d), Some(h), Some(mi), Some(s)) = (
        num(6, 4), num(10, 2), num(12, 2), num(15, 2), num(17, 2), num(19, 2),
    ) else {
        return 0;
    };
    match chrono::Local.with_ymd_and_hms(y as i32, mo as u32, d as u32, h as u32, mi as u32, s as u32) {
        chrono::LocalResult::Single(dt) => dt.timestamp_millis(),
        _ => 0,
    }
}

pub fn remove_backup(backups_dir: &Path, name: &str) -> AppResult<bool> {
    if !is_valid_backup_name(name) {
        return Err(AppError::Invalid("非法的备份名".into()));
    }
    std::fs::remove_dir_all(backups_dir.join(name))?;
    Ok(true)
}

fn is_valid_backup_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.len() == 19
        && bytes.starts_with(b"backup-")
        && bytes[8] == b'-'
        && bytes[6..10].iter().all(|b| b.is_ascii_digit())
        && bytes[9..15].iter().all(|b| b.is_ascii_digit())
        && bytes[15..19].iter().all(|b| b.is_ascii_digit())
}

/// 恢复：复制备份覆盖当前数据库与附件，随后应用自动重启生效。
pub fn restore_backup(
    app_handle: &tauri::AppHandle,
    conn: &mut Connection,
    db_path: &Path,
    attachments_dir: &Path,
    backups_dir: &Path,
    name: &str,
) -> AppResult<bool> {
    if !is_valid_backup_name(name) {
        return Err(AppError::Invalid("非法的备份名".into()));
    }
    let dir = backups_dir.join(name);
    if !dir.join("data.db").exists() {
        return Err(AppError::Invalid("备份文件不完整".into()));
    }

    // 先关闭当前连接（用内存连接占位后丢弃），再覆盖文件
    let _ = std::mem::replace(conn, Connection::open_in_memory()?);
    for suffix in ["", "-wal", "-shm"] {
        let src = dir.join(format!("data.db{suffix}"));
        if src.exists() {
            std::fs::copy(&src, Path::new(&format!("{}{}", db_path.display(), suffix)))?;
        }
    }
    copy_dir(&dir.join("attachments"), attachments_dir)?;

    // 重启应用使恢复生效
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).spawn();
    }
    app_handle.exit(0);
    Ok(true)
}
