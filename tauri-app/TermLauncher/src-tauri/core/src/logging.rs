//! 轻量日志：文件日志（按天滚动，保留 14 天）+ 内存环形缓冲（供日志页）+ 可注入的推送回调。
//!
//! 与 WPF 版保持一致：
//! - 文件日志级别由配置 `logLevel` 控制，可在运行时调整；
//! - 界面日志只收集 Information 及以上级别，最多 500 条。

use crate::console::ConsoleOutput;
use crate::models::LogEntry;
use chrono::Local;
use std::collections::VecDeque;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};

pub const LOG_EVENT: &str = "log-entry";
pub const MAX_UI_ENTRIES: usize = 500;
const MAX_LOG_FILES: usize = 14;

/// 日志推送回调（Tauri 层用它转发事件；测试时传 None）。
pub type LogSink = Arc<dyn Fn(&LogEntry) + Send + Sync>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    Trace,
    Debug,
    Information,
    Warning,
    Error,
    Critical,
}

impl LogLevel {
    /// 解析配置中的级别名；无法识别时返回 None（保持当前级别）。
    pub fn parse(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "trace" => Some(LogLevel::Trace),
            "debug" => Some(LogLevel::Debug),
            "information" | "info" => Some(LogLevel::Information),
            "warning" | "warn" => Some(LogLevel::Warning),
            "error" => Some(LogLevel::Error),
            "critical" | "fatal" => Some(LogLevel::Critical),
            _ => None,
        }
    }

    pub fn text(self) -> &'static str {
        match self {
            LogLevel::Trace => "TRACE",
            LogLevel::Debug => "DEBUG",
            LogLevel::Information => "INFO",
            LogLevel::Warning => "WARN",
            LogLevel::Error => "ERROR",
            LogLevel::Critical => "FATAL",
        }
    }
}

pub struct Logger {
    level: RwLock<LogLevel>,
    log_dir: PathBuf,
    buffer: Mutex<VecDeque<LogEntry>>,
    seq: AtomicU64,
    sink: Option<LogSink>,
    console: ConsoleOutput,
    last_pruned_day: Mutex<String>,
}

impl Logger {
    pub fn new(log_dir: PathBuf, level: LogLevel, sink: Option<LogSink>) -> Self {
        let _ = std::fs::create_dir_all(&log_dir);
        Self {
            level: RwLock::new(level),
            log_dir,
            buffer: Mutex::new(VecDeque::with_capacity(MAX_UI_ENTRIES)),
            seq: AtomicU64::new(0),
            sink,
            console: ConsoleOutput::new(),
            last_pruned_day: Mutex::new(String::new()),
        }
    }

    /// 显示或隐藏调试控制台窗口。
    pub fn set_console_visible(&self, visible: bool) {
        self.console.set_visible(visible);
    }

    pub fn level(&self) -> LogLevel {
        *self.level.read().unwrap_or_else(|e| e.into_inner())
    }

    /// 调整文件日志级别。无效名称被忽略（与 WPF 版 `SetMinimumLevel(string)` 一致）。
    pub fn set_level_from_str(&self, level_name: &str) {
        if let Some(level) = LogLevel::parse(level_name) {
            *self.level.write().unwrap_or_else(|e| e.into_inner()) = level;
        }
    }

    pub fn info(&self, category: &str, message: impl Into<String>) {
        self.log(LogLevel::Information, category, message.into());
    }

    pub fn warn(&self, category: &str, message: impl Into<String>) {
        self.log(LogLevel::Warning, category, message.into());
    }

    pub fn error(&self, category: &str, message: impl Into<String>) {
        self.log(LogLevel::Error, category, message.into());
    }

    pub fn log(&self, level: LogLevel, category: &str, message: String) {
        if level < self.level() {
            return;
        }

        let now = Local::now();
        let file_line = format!(
            "{} [{}] {}: {}\n",
            now.format("%Y-%m-%d %H:%M:%S%.3f"),
            level.text(),
            category,
            message
        );
        self.append_to_file(&now.format("%Y%m%d").to_string(), &file_line);
        self.console.write_line(file_line.trim_end());

        // 界面日志只展示 Information 及以上，避免调试信息刷屏。
        if level < LogLevel::Information {
            return;
        }

        let seq = self.seq.fetch_add(1, Ordering::SeqCst) + 1;
        let entry = LogEntry {
            seq,
            time: now.format("%Y-%m-%d %H:%M:%S").to_string(),
            level: level.text().to_string(),
            message: format!("[{}] {}", category, message),
        };

        {
            let mut buffer = self.buffer.lock().unwrap_or_else(|e| e.into_inner());
            if buffer.len() >= MAX_UI_ENTRIES {
                buffer.pop_front();
            }
            buffer.push_back(entry.clone());
        }

        if let Some(sink) = &self.sink {
            sink(&entry);
        }
    }

    pub fn entries(&self) -> Vec<LogEntry> {
        self.buffer
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .cloned()
            .collect()
    }

    pub fn clear(&self) {
        self.buffer
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
    }

    fn append_to_file(&self, day: &str, line: &str) {
        if let Err(err) = std::fs::create_dir_all(&self.log_dir) {
            let _ = err;
            return;
        }

        let path = self.log_dir.join(format!("log-{day}.log"));
        let result = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .and_then(|mut file| file.write_all(line.as_bytes()));

        // 日志写失败不影响业务。
        let _ = result;

        let should_prune = {
            let mut last = self
                .last_pruned_day
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            if last.as_str() == day {
                false
            } else {
                *last = day.to_string();
                true
            }
        };

        if should_prune {
            self.prune_old_logs();
        }
    }

    fn prune_old_logs(&self) {
        let Ok(entries) = std::fs::read_dir(&self.log_dir) else {
            return;
        };

        let mut files: Vec<(std::time::SystemTime, PathBuf)> = entries
            .filter_map(|e| e.ok())
            .filter(|e| {
                let name = e.file_name();
                let name = name.to_string_lossy();
                name.starts_with("log-") && name.ends_with(".log")
            })
            .filter_map(|e| {
                let modified = e.metadata().ok()?.modified().ok()?;
                Some((modified, e.path()))
            })
            .collect();

        files.sort_by_key(|a| std::cmp::Reverse(a.0));

        for (_, stale) in files.into_iter().skip(MAX_LOG_FILES) {
            let _ = std::fs::remove_file(stale);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_logger() -> (tempfile::TempDir, Logger) {
        let dir = tempfile::tempdir().expect("temp dir");
        let logger = Logger::new(dir.path().to_path_buf(), LogLevel::Information, None);
        (dir, logger)
    }

    #[test]
    fn parses_levels() {
        assert_eq!(LogLevel::parse("information"), Some(LogLevel::Information));
        assert_eq!(LogLevel::parse("WARN"), Some(LogLevel::Warning));
        assert_eq!(LogLevel::parse("None"), None);
    }

    #[test]
    fn writes_file_and_keeps_buffer() {
        let (_dir, logger) = test_logger();
        logger.info("Test", "hello");
        logger.warn("Test", "warn");

        let entries = logger.entries();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].level, "INFO");
        assert!(entries[1].message.contains("[Test] warn"));

        let file = std::fs::read_dir(&logger.log_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .find(|e| e.file_name().to_string_lossy().starts_with("log-"))
            .expect("log file");
        let text = std::fs::read_to_string(file.path()).unwrap();
        assert!(text.contains("[INFO] Test: hello"));
    }

    #[test]
    fn debug_not_collected_for_ui() {
        let (_dir, logger) = test_logger();
        logger.log(LogLevel::Debug, "Test", "hidden".to_string());
        assert!(logger.entries().is_empty());
    }
}
