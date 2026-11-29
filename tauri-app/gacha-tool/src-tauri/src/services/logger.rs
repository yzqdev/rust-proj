//! services/logger.rs —— 对应 Go services/logger.go。

use crate::services::hub;
use crate::services::paths::{ensure_directories, logs_dir, panic_dir};
use chrono::{Datelike, Local};

pub const LOG_INFO: &str = "info";
pub const LOG_WARN: &str = "warn";
pub const LOG_ERROR: &str = "error";

pub fn stamp() -> String {
    Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

fn log_file_name() -> String {
    format!("GachaTool_Log_{}.log", Local::now().format("%Y%m%d"))
}

/// 写一行日志并实时推给 UI；写入失败不影响业务
pub fn log(level: &str, message: &str, scope: &str) {
    ensure_directories();
    let line = format!("[{}] [{}] [{}] {}\n", stamp(), level.to_uppercase(), scope, message);
    let path = logs_dir().join(log_file_name());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).write(true).open(&path) {
        use std::io::Write;
        let _ = f.write_all(line.as_bytes());
    }
    hub::log_line(level, message, &stamp());
}

#[macro_export]
macro_rules! log_infof {
    ($scope:expr, $($arg:tt)*) => { $crate::services::logger::log($crate::services::logger::LOG_INFO, &format!($($arg)*), $scope) };
}
#[macro_export]
macro_rules! log_warnf {
    ($scope:expr, $($arg:tt)*) => { $crate::services::logger::log($crate::services::logger::LOG_WARN, &format!($($arg)*), $scope) };
}
#[macro_export]
macro_rules! log_errorf {
    ($scope:expr, $($arg:tt)*) => { $crate::services::logger::log($crate::services::logger::LOG_ERROR, &format!($($arg)*), $scope) };
}

/// 写崩溃报告，返回文件路径（与 Go 版 API 对齐保留）
#[allow(dead_code)]
pub fn write_panic(err: &str) -> String {
    ensure_directories();
    let name = format!("GachaTool_Panic_{}.panic.log", Local::now().format("%Y%m%d_%H%M%S"));
    let text = format!("[{}] {}\n", stamp(), err);
    let path = panic_dir().join(name);
    let _ = std::fs::write(&path, text);
    path.to_string_lossy().into_owned()
}

/// 列出日志文件（按文件名倒序 = 新的前）
pub fn list_logs() -> Vec<crate::services::types::LogFileEntry> {
    ensure_directories();
    let mut out = Vec::new();
    let dir = logs_dir();
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return out;
    };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".log") {
            continue;
        }
        let Ok(meta) = e.metadata() else { continue };
        // GachaTool_Log_20260101.log → 2026-01-01
        let mut date = name.clone();
        if let Some(last) = name.trim_end_matches(".log").rsplit('_').next() {
            if last.len() == 8 && last.chars().all(|c| c.is_ascii_digit()) {
                let y = &last[0..4];
                let m = &last[4..6];
                let d = &last[6..8];
                date = format!("{y}-{m}-{d}");
            }
        }
        out.push(crate::services::types::LogFileEntry {
            date,
            file_name: name,
            size: meta.len() as i64,
        });
    }
    // 按文件名倒序
    out.sort_by(|a, b| b.file_name.cmp(&a.file_name));
    out
}

/// 读取一份日志文件全文
pub fn read_log(file_name: &str) -> Result<String, String> {
    let target = logs_dir().join(file_name);
    if !target.exists() {
        return Err("日志文件不存在".into());
    }
    std::fs::read(&target)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .map_err(|e| e.to_string())
}

/// 清空全部日志
pub fn clear_logs() {
    ensure_directories();
    if let Ok(entries) = std::fs::read_dir(logs_dir()) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if name.ends_with(".log") {
                let _ = std::fs::remove_file(logs_dir().join(name));
            }
        }
    }
}

/// 当前日期（供按日分卷日志文件名使用）
#[allow(dead_code)]
pub fn today_ymd() -> (i32, u32, u32) {
    let n = Local::now();
    (n.year(), n.month(), n.day())
}
