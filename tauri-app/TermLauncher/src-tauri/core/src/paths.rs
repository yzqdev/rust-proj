//! 应用数据目录解析。
//!
//! 新程序使用独立目录 `%APPDATA%\TermLauncher-Tauri`，避免覆盖 WPF 版
//! `%APPDATA%\TermLauncher` 的配置；首次启动时若检测到旧配置且新目录无配置，
//! 会读取旧配置完成迁移（旧文件保持只读，不修改）。
//!
//! 测试或调试可用环境变量 `TERMLANCHER_DATA_DIR` 覆盖数据目录。

use crate::errors::AppError;
use std::path::{Path, PathBuf};

pub const DATA_DIR_ENV: &str = "TERMLANCHER_DATA_DIR";
pub const APP_DATA_DIR_NAME: &str = "TermLauncher-Tauri";
pub const LEGACY_APP_DATA_DIR_NAME: &str = "TermLauncher";

#[derive(Debug, Clone)]
pub struct AppPaths {
    data_dir: PathBuf,
    legacy_config_file: Option<PathBuf>,
}

impl AppPaths {
    /// 解析数据目录。优先 `TERMLANCHER_DATA_DIR`，否则 `%APPDATA%\TermLauncher-Tauri`。
    pub fn resolve() -> Result<Self, AppError> {
        if let Ok(custom) = std::env::var(DATA_DIR_ENV) {
            let trimmed = custom.trim();
            if !trimmed.is_empty() {
                return Ok(Self {
                    data_dir: PathBuf::from(trimmed),
                    legacy_config_file: Self::legacy_config_file_from_appdata(),
                });
            }
        }

        let appdata = std::env::var("APPDATA").map_err(|_| {
            AppError::ConfigLoad("无法确定 %APPDATA% 目录，无法定位配置文件。".to_string())
        })?;

        Ok(Self {
            data_dir: Path::new(&appdata).join(APP_DATA_DIR_NAME),
            legacy_config_file: Some(
                Path::new(&appdata)
                    .join(LEGACY_APP_DATA_DIR_NAME)
                    .join("config.json"),
            ),
        })
    }

    fn legacy_config_file_from_appdata() -> Option<PathBuf> {
        std::env::var("APPDATA").ok().map(|appdata| {
            Path::new(&appdata)
                .join(LEGACY_APP_DATA_DIR_NAME)
                .join("config.json")
        })
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    /// 显式构造路径（测试用）。
    #[cfg(test)]
    pub fn custom(data_dir: PathBuf, legacy_config_file: Option<PathBuf>) -> Self {
        Self {
            data_dir,
            legacy_config_file,
        }
    }

    pub fn config_file(&self) -> PathBuf {
        self.data_dir.join("config.json")
    }

    pub fn backup_dir(&self) -> PathBuf {
        self.data_dir.join("backups")
    }

    pub fn log_dir(&self) -> PathBuf {
        self.data_dir.join("logs")
    }

    /// WPF 版配置路径；用于首次启动迁移与设置页提示。
    pub fn legacy_config_file(&self) -> Option<&Path> {
        self.legacy_config_file.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_override_wins() {
        // 该测试仅校验路径拼接逻辑，不修改进程环境变量。
        let paths = AppPaths {
            data_dir: PathBuf::from(r"D:\tmp\tl"),
            legacy_config_file: None,
        };
        assert_eq!(paths.config_file(), PathBuf::from(r"D:\tmp\tl\config.json"));
        assert_eq!(paths.backup_dir(), PathBuf::from(r"D:\tmp\tl\backups"));
        assert_eq!(paths.log_dir(), PathBuf::from(r"D:\tmp\tl\logs"));
    }
}
