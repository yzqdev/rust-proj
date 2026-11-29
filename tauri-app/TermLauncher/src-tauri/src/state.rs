//! 应用状态装配：路径、日志、配置存储、校验器、启动服务。

use std::sync::Arc;
use tauri::{AppHandle, Emitter};
use termlauncher_core::config::ConfigStore;
use termlauncher_core::errors::AppError;
use termlauncher_core::logging::{LOG_EVENT, LogLevel, LogSink, Logger};
use termlauncher_core::models::{LogEntry, RuntimeInfo};
use termlauncher_core::paths::AppPaths;
use termlauncher_core::platform::{ShellLocator, SystemShellLocator};
use termlauncher_core::service::WorkspaceService;
use termlauncher_core::terminal::{TerminalLauncher, WindowsTerminalService};
use termlauncher_core::validation::WorkspaceValidator;

pub struct AppState {
    pub store: Arc<ConfigStore>,
    pub service: Arc<WorkspaceService>,
    pub logger: Arc<Logger>,
}

impl AppState {
    pub fn initialize(app: AppHandle) -> Result<Self, AppError> {
        let paths = AppPaths::resolve()?;
        std::fs::create_dir_all(paths.data_dir()).map_err(|error| {
            AppError::ConfigLoad(format!(
                "创建数据目录失败：{}。{error}",
                paths.data_dir().display()
            ))
        })?;

        let handle = app.clone();
        let sink: LogSink = Arc::new(move |entry: &LogEntry| {
            let _ = handle.emit(LOG_EVENT, entry);
        });

        let logger = Arc::new(Logger::new(
            paths.log_dir(),
            LogLevel::Information,
            Some(sink),
        ));

        let shell_locator: Arc<dyn ShellLocator> = Arc::new(SystemShellLocator);
        let validator = Arc::new(WorkspaceValidator::new(Some(shell_locator)));
        let store = Arc::new(ConfigStore::new(paths, logger.clone(), validator.clone()));

        match store.load() {
            Ok(config) => {
                logger.set_level_from_str(&config.log_level);
                logger.set_console_visible(config.show_console);
                logger.info(
                    "Application",
                    format!(
                        "TermLauncher 已启动，配置文件：{}",
                        store.paths().config_file().display()
                    ),
                );
            }
            Err(error) => {
                logger.error("Application", format!("配置加载失败：{error}"));
            }
        }

        let terminal: Arc<dyn TerminalLauncher> =
            Arc::new(WindowsTerminalService::new(logger.clone()));
        let service = Arc::new(WorkspaceService::new(
            store.clone(),
            terminal,
            validator,
            logger.clone(),
        ));

        Ok(Self {
            store,
            service,
            logger,
        })
    }

    pub fn runtime_info(&self) -> RuntimeInfo {
        let paths = self.store.paths();
        let legacy = self.store.legacy_migration();
        let config = self.store.load().ok();

        let availability = match &config {
            Some(config) => self
                .service
                .check_availability(Some(&config.terminal.executable)),
            None => self.service.check_availability(None),
        };

        RuntimeInfo {
            data_dir: paths.data_dir().display().to_string(),
            config_path: paths.config_file().display().to_string(),
            backup_dir: paths.backup_dir().display().to_string(),
            log_dir: paths.log_dir().display().to_string(),
            legacy_config_path: paths
                .legacy_config_file()
                .map(|p| p.display().to_string())
                .unwrap_or_default(),
            legacy_config_migrated: legacy.migrated,
            legacy_migration_error: legacy.error,
            wt_available: availability.is_available,
            wt_path: availability.executable_path,
            version: env!("CARGO_PKG_VERSION").to_string(),
            current_dir: std::env::current_dir()
                .map(|p| p.display().to_string())
                .unwrap_or_default(),
        }
    }
}
