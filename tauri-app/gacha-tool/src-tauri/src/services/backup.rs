//! services/backup.rs —— 对应 Go services/backup.go。
//! 全量数据目录 zip 备份 / 恢复 / 清理。

use crate::services::paths::{app_root, data_root, ensure_directories};
use chrono::{Datelike as _, Timelike as _};
use std::io::{Read, Write};
use std::path::Path;

const BACKUP_NAME_CONST: &str = ".GachaToolBackup";

fn data_backup_path() -> std::path::PathBuf {
    data_root().join(BACKUP_NAME_CONST)
}

/// 压缩整个 GachaTool 数据目录
pub fn backup_data() -> Result<String, String> {
    ensure_directories();
    let target = data_backup_path();
    let out = std::fs::File::create(&target).map_err(|e| e.to_string())?;
    let mut zw = zip::ZipWriter::new(out);
    let root = app_root();
    let _ = zip_folder(&mut zw, &root, &root, "");
    zw.finish().map_err(|e| e.to_string())?;
    Ok(target.to_string_lossy().into_owned())
}

fn zip_folder(zw: &mut zip::ZipWriter<std::fs::File>, _root: &Path, dir: &Path, prefix: &str) -> Result<(), String> {
    let entries = std::fs::read_dir(dir).map_err(|e| e.to_string())?;
    for e in entries.flatten() {
        let full = e.path();
        let name = e.file_name().to_string_lossy().into_owned();
        let rel = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}/{name}")
        };
        if full.is_dir() {
            zip_folder(zw, _root, &full, &rel)?;
            continue;
        }
        let Ok(info) = e.metadata() else { continue };
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        // zip 2.x：经 DateTime 设置 mtime；解析失败时使用默认 1980 时间戳
        let opts = match info.modified().ok().and_then(|now| {
            let dt: chrono::DateTime<chrono::Local> = now.into();
            zip::DateTime::from_date_and_time(
                dt.year().clamp(1980, 2107) as u16,
                dt.month() as u8,
                dt.day() as u8,
                dt.hour() as u8,
                dt.minute() as u8,
                dt.second() as u8,
            )
            .ok()
        }) {
            Some(zdt) => opts.last_modified_time(zdt),
            None => opts,
        };
        if zw.start_file(rel.clone(), opts).is_err() {
            continue;
        }
        if let Ok(mut src) = std::fs::File::open(&full) {
            let mut buf = Vec::new();
            if src.read_to_end(&mut buf).is_ok() {
                let _ = zw.write_all(&buf);
            }
        }
    }
    Ok(())
}

/// 从备份恢复；恢复前先把当前数据另存一份
pub fn restore_data(file_path: &str) -> Result<(), String> {
    let path = Path::new(file_path);
    if !path.exists() {
        return Err("备份文件不存在".into());
    }
    let p = file_path.to_lowercase();
    if !p.ends_with(".gachatoolbackup") && !p.ends_with(".zip") {
        return Err("不支持的备份文件格式".into());
    }
    let safeguard = format!("{}.before-restore", data_backup_path().to_string_lossy());
    if data_backup_path().exists() {
        let _ = std::fs::remove_file(&safeguard);
    }
    if app_root().exists() {
        zip_directory(&app_root(), Path::new(&safeguard))?;
    }
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut zr = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_dir_all(app_root());
    let _ = std::fs::create_dir_all(app_root());
    for i in 0..zr.len() {
        let Ok(mut f) = zr.by_index(i) else { continue };
        let name = f.name().to_string();
        if name.contains("..") {
            continue;
        }
        let target = data_root().join(name.replace('/', "\\"));
        if f.is_dir() {
            let _ = std::fs::create_dir_all(&target);
            continue;
        }
        if let Some(parent) = target.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let mut buf = Vec::new();
        if f.read_to_end(&mut buf).is_ok() {
            let _ = std::fs::write(&target, buf);
        }
    }
    ensure_directories();
    Ok(())
}

fn zip_directory(dir: &Path, target: &Path) -> Result<(), String> {
    let out = std::fs::File::create(target).map_err(|e| e.to_string())?;
    let mut zw = zip::ZipWriter::new(out);
    zip_folder(&mut zw, dir, dir, "")?;
    zw.finish().map_err(|e| e.to_string())?;
    Ok(())
}

/// 清空应用数据（保留目录结构）
pub fn clear_data() {
    let root = app_root();
    if !root.exists() {
        return;
    }
    if let Ok(entries) = std::fs::read_dir(&root) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                let _ = std::fs::remove_dir_all(&p);
            } else {
                let _ = std::fs::remove_file(&p);
            }
        }
    }
    ensure_directories();
}

/// 列出数据备份（新在前；与 Go 版 API 对齐保留）
#[allow(dead_code)]
pub fn list_data_backups() -> Vec<crate::services::types::DataBackupEntry> {
    ensure_directories();
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(data_root()) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let lower = name.to_lowercase();
            let is_backup =
                lower.contains("backup") && (lower.ends_with(".zip") || lower.ends_with(".gachatoolbackup"));
            if !is_backup {
                continue;
            }
            let Ok(info) = e.metadata() else { continue };
            let mtime = info.modified().unwrap_or(std::time::SystemTime::UNIX_EPOCH);
            let time = mtime
                .duration_since(std::time::SystemTime::UNIX_EPOCH)
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0);
            out.push(crate::services::types::DataBackupEntry {
                name,
                path: e.path().to_string_lossy().into_owned(),
                size: info.len() as i64,
                time,
            });
        }
    }
    out.sort_by(|a, b| b.time.cmp(&a.time));
    out
}
