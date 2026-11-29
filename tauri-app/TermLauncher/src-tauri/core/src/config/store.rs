//! JSON 配置存取：
//! - 首次启动生成默认配置；若存在 WPF 版配置且本程序还没有配置，则迁移旧配置（旧文件只读）；
//! - 保存前整体校验、覆盖前自动备份（保留最近 10 份）、临时文件 + 原子替换；
//! - 导出 / 导入（导入后由调用方决定是否落盘）。

use crate::config::{defaults, lenient, migrator};
use crate::errors::AppError;
use crate::logging::Logger;
use crate::models::{ConfigValidationReport, ValidationSeverity, WorkspaceConfig};
use crate::paths::AppPaths;
use crate::validation::WorkspaceValidator;
use chrono::Local;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const MAX_BACKUPS: usize = 10;

#[derive(Debug, Clone, Default)]
pub struct LegacyMigrationState {
    pub migrated: bool,
    pub error: Option<String>,
}

pub struct ConfigStore {
    paths: AppPaths,
    logger: Arc<Logger>,
    validator: Arc<WorkspaceValidator>,
    legacy_state: Mutex<LegacyMigrationState>,
}

impl ConfigStore {
    pub fn new(paths: AppPaths, logger: Arc<Logger>, validator: Arc<WorkspaceValidator>) -> Self {
        Self {
            paths,
            logger,
            validator,
            legacy_state: Mutex::new(LegacyMigrationState::default()),
        }
    }

    pub fn paths(&self) -> &AppPaths {
        &self.paths
    }

    pub fn legacy_migration(&self) -> LegacyMigrationState {
        self.legacy_state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// 加载配置。文件不存在时：优先迁移 WPF 版配置，否则生成默认配置并写入。
    pub fn load(&self) -> Result<WorkspaceConfig, AppError> {
        let config_file = self.paths.config_file();

        if !config_file.exists() {
            if let Some(legacy) = self.paths.legacy_config_file()
                && legacy.is_file()
            {
                match self.read_config(legacy, "配置") {
                    Ok(config) => {
                        // 迁移写入不做整体校验：旧配置可能引用了当前机器不存在的目录，
                        // 逐工作区校验会在界面上单独提示，不应阻塞迁移。
                        self.write_config(&config, false, false)?;
                        self.set_legacy_state(true, None);
                        self.logger.info(
                            "ConfigStore",
                            format!(
                                "已从 WPF 配置迁移：{} → {}",
                                legacy.display(),
                                config_file.display()
                            ),
                        );
                        return Ok(config);
                    }
                    Err(error) => {
                        let message = error.to_string();
                        self.set_legacy_state(false, Some(message.clone()));
                        self.logger.warn(
                            "ConfigStore",
                            format!("读取旧配置失败，已改用默认配置：{message}"),
                        );
                    }
                }
            }

            self.logger.info(
                "ConfigStore",
                format!("配置文件不存在，生成默认配置：{}", config_file.display()),
            );
            let config = defaults::create_default();
            // 默认配置中的路径来自原脚本，可能在本机不存在；不做整体校验，避免首次启动失败。
            self.write_config(&config, false, false)?;
            return Ok(config);
        }

        self.read_config(&config_file, "配置")
    }

    /// 保存配置：整体校验（Error 阻断）、覆盖前备份、原子替换。
    pub fn save(&self, config: &WorkspaceConfig) -> Result<(), AppError> {
        self.write_config(config, true, true)
    }

    /// 导出配置到指定文件（目录自动创建，覆盖已存在文件）。
    pub fn export(&self, config: &WorkspaceConfig, target_path: &str) -> Result<(), AppError> {
        if target_path.trim().is_empty() {
            return Err(AppError::InvalidArgument("导出路径不能为空。".to_string()));
        }

        let target = absolute_path(target_path)?;
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                AppError::Io(format!("创建导出目录失败：{}。{}", parent.display(), e))
            })?;
        }

        let text = serialize(config)?;
        std::fs::write(&target, text).map_err(|e| {
            AppError::ConfigSave(format!("导出配置失败：{}。{}", target.display(), e))
        })?;

        self.logger
            .info("ConfigStore", format!("配置已导出：{}", target.display()));
        Ok(())
    }

    /// 从指定文件导入配置：读取 + 迁移 + 校验，不落盘。
    pub fn import(&self, source_path: &str) -> Result<WorkspaceConfig, AppError> {
        if source_path.trim().is_empty() {
            return Err(AppError::InvalidArgument("导入路径不能为空。".to_string()));
        }

        let source = PathBuf::from(source_path.trim());
        if !source.is_file() {
            return Err(AppError::ConfigLoad(format!(
                "导入文件不存在：{}",
                source.display()
            )));
        }

        let config = self.read_config(&source, "导入")?;
        let report = self.validator.validate_config(&config);

        if !report.is_valid {
            return Err(AppError::ConfigSave(format!(
                "导入的配置校验未通过，已取消导入。\n{}",
                format_errors(&report)
            )));
        }

        Ok(config)
    }

    fn write_config(
        &self,
        config: &WorkspaceConfig,
        validate: bool,
        backup: bool,
    ) -> Result<(), AppError> {
        if validate {
            let report = self.validator.validate_config(config);
            if !report.is_valid {
                return Err(AppError::ConfigSave(format!(
                    "配置校验未通过，已取消保存：\n{}",
                    format_errors(&report)
                )));
            }
        }

        let config_file = self.paths.config_file();
        if let Some(parent) = config_file.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                AppError::ConfigSave(format!("创建配置目录失败：{}。{}", parent.display(), e))
            })?;
        }

        if backup {
            std::fs::create_dir_all(self.paths.backup_dir()).map_err(|e| {
                AppError::ConfigSave(format!(
                    "创建备份目录失败：{}。{}",
                    self.paths.backup_dir().display(),
                    e
                ))
            })?;
            self.backup_existing();
        }

        let text = serialize(config)?;
        let temp_path = config_file.with_extension("json.tmp");

        std::fs::write(&temp_path, text).map_err(|e| {
            AppError::ConfigSave(format!(
                "配置写入临时文件失败：{}。{}",
                temp_path.display(),
                e
            ))
        })?;

        std::fs::rename(&temp_path, &config_file).map_err(|e| {
            AppError::ConfigSave(format!(
                "配置文件替换失败：{}。{}",
                config_file.display(),
                e
            ))
        })?;

        self.logger.info(
            "ConfigStore",
            format!("配置已保存：{}", config_file.display()),
        );
        Ok(())
    }

    fn read_config(&self, path: &Path, kind: &str) -> Result<WorkspaceConfig, AppError> {
        let text = std::fs::read_to_string(path).map_err(|e| {
            AppError::ConfigLoad(format!("{}文件读取失败：{}。{}", kind, path.display(), e))
        })?;

        if text.trim().is_empty() {
            return Err(AppError::ConfigLoad(format!(
                "{}文件内容为空：{}",
                kind,
                path.display()
            )));
        }

        let normalized = lenient::normalize_json(&text);
        let value: serde_json::Value = serde_json::from_str(&normalized).map_err(|e| {
            AppError::ConfigLoad(format!(
                "{}文件不是有效的 JSON：{}。{}",
                kind,
                path.display(),
                e
            ))
        })?;

        if !value.is_object() {
            return Err(AppError::ConfigLoad(format!(
                "{}文件不是有效的 JSON：{}。根节点必须是对象。",
                kind,
                path.display()
            )));
        }

        if value.get("terminal").is_none() || value.get("workspaces").is_none() {
            return Err(AppError::ConfigLoad(format!(
                "配置缺少 terminal 或 workspaces 节点：{}",
                path.display()
            )));
        }

        let config: WorkspaceConfig = serde_json::from_value(value).map_err(|e| {
            AppError::ConfigLoad(format!(
                "{}文件不是有效的 JSON：{}。{}",
                kind,
                path.display(),
                e
            ))
        })?;

        migrator::migrate(config)
    }

    fn backup_existing(&self) {
        let config_file = self.paths.config_file();
        if !config_file.exists() {
            return;
        }

        let backup_directory = self.paths.backup_dir();
        let stamp = Local::now().format("%Y%m%d-%H%M%S");
        let backup_path = backup_directory.join(format!("config-{stamp}.json"));

        match std::fs::copy(&config_file, &backup_path) {
            Ok(_) => {
                self.logger.info(
                    "ConfigStore",
                    format!("已备份旧配置：{}", backup_path.display()),
                );
                self.prune_old_backups();
            }
            Err(error) => self
                .logger
                .warn("ConfigStore", format!("备份旧配置失败，继续保存：{error}")),
        }
    }

    fn prune_old_backups(&self) {
        let Ok(entries) = std::fs::read_dir(self.paths.backup_dir()) else {
            return;
        };

        let mut files: Vec<(std::time::SystemTime, PathBuf)> = entries
            .filter_map(|e| e.ok())
            .filter(|e| {
                let name = e.file_name();
                let name = name.to_string_lossy();
                name.starts_with("config-") && name.ends_with(".json")
            })
            .filter_map(|e| {
                let modified = e.metadata().ok()?.modified().ok()?;
                Some((modified, e.path()))
            })
            .collect();

        files.sort_by_key(|a| std::cmp::Reverse(a.0));

        for (_, stale) in files.into_iter().skip(MAX_BACKUPS) {
            if let Err(error) = std::fs::remove_file(&stale) {
                self.logger.warn(
                    "ConfigStore",
                    format!("删除过期备份失败：{}。{error}", stale.display()),
                );
            }
        }
    }

    fn set_legacy_state(&self, migrated: bool, error: Option<String>) {
        let mut state = self.legacy_state.lock().unwrap_or_else(|e| e.into_inner());
        state.migrated = migrated;
        state.error = error;
    }
}

fn serialize(config: &WorkspaceConfig) -> Result<String, AppError> {
    serde_json::to_string_pretty(config)
        .map_err(|e| AppError::ConfigSave(format!("配置序列化失败：{e}")))
}

fn absolute_path(target: &str) -> Result<PathBuf, AppError> {
    let path = PathBuf::from(target.trim());
    if path.is_absolute() {
        return Ok(path);
    }

    std::env::current_dir()
        .map(|dir| dir.join(path))
        .map_err(|e| AppError::Io(format!("无法解析导出路径：{e}")))
}

fn format_errors(report: &ConfigValidationReport) -> String {
    report
        .global_issues
        .iter()
        .chain(report.workspaces.iter().flat_map(|w| w.issues.iter()))
        .filter(|i| i.severity == ValidationSeverity::Error)
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logging::LogLevel;
    use crate::models::{TerminalCommand, TerminalCommandType, WorkspaceDefinition};
    use tempfile::TempDir;

    fn test_store(dir: &Path, legacy: Option<PathBuf>) -> ConfigStore {
        let logger = Arc::new(Logger::new(dir.join("logs"), LogLevel::Information, None));
        let validator = Arc::new(WorkspaceValidator::new(None));
        ConfigStore::new(
            AppPaths::custom(dir.to_path_buf(), legacy),
            logger,
            validator,
        )
    }

    fn valid_workspace(dir: &Path) -> WorkspaceDefinition {
        WorkspaceDefinition {
            id: "valid".to_string(),
            name: "Valid".to_string(),
            description: None,
            working_directory: dir.to_string_lossy().to_string(),
            terminal_title: "Valid".to_string(),
            shell: "pwsh".to_string(),
            shell_arguments: None,
            commands: vec![TerminalCommand {
                command_type: TerminalCommandType::None,
                ..Default::default()
            }],
            environment_variables: Default::default(),
            enabled: true,
            order: 1,
            tags: Vec::new(),
        }
    }

    fn config_with(workspaces: Vec<WorkspaceDefinition>) -> WorkspaceConfig {
        WorkspaceConfig {
            version: 1,
            terminal: Default::default(),
            log_level: "Information".to_string(),
            show_console: false,
            workspaces,
        }
    }

    #[test]
    fn first_load_generates_default_config() {
        let dir = TempDir::new().unwrap();
        let store = test_store(dir.path(), None);

        let config = store.load().unwrap();

        assert_eq!(config.workspaces.len(), 5);
        let ids: Vec<&str> = config.workspaces.iter().map(|w| w.id.as_str()).collect();
        assert_eq!(
            ids,
            vec!["workbuddy", "qoder", "zcode", "douyin-spider", "waiting"]
        );
        assert!(store.paths().config_file().is_file());
    }

    #[test]
    fn corrupt_json_reports_load_error() {
        let dir = TempDir::new().unwrap();
        std::fs::write(dir.path().join("config.json"), "{ not valid json !!!").unwrap();

        let error = test_store(dir.path(), None).load().unwrap_err();
        assert!(error.to_string().contains("不是有效的 JSON"));
    }

    #[test]
    fn higher_version_is_rejected() {
        let dir = TempDir::new().unwrap();
        std::fs::write(
            dir.path().join("config.json"),
            r#"{"version": 99, "terminal": {}, "workspaces": []}"#,
        )
        .unwrap();

        let error = test_store(dir.path(), None).load().unwrap_err();
        assert!(error.to_string().contains("高于当前支持的版本"));
    }

    #[test]
    fn missing_nodes_report_clear_error() {
        let dir = TempDir::new().unwrap();
        std::fs::write(dir.path().join("config.json"), r#"{"version": 1}"#).unwrap();

        let error = test_store(dir.path(), None).load().unwrap_err();
        assert!(error.to_string().contains("terminal"));
    }

    #[test]
    fn comments_and_trailing_commas_are_accepted() {
        let dir = TempDir::new().unwrap();
        std::fs::write(
            dir.path().join("config.json"),
            "// comment\n{\"version\": 1, \"terminal\": {}, \"workspaces\": [], \"extra\": true,}",
        )
        .unwrap();

        let config = test_store(dir.path(), None).load().unwrap();
        assert!(config.workspaces.is_empty());
        assert!(!config.show_console, "缺省 showConsole 必须为 false");
    }

    #[test]
    fn save_creates_backup_and_keeps_at_most_ten() {
        let dir = TempDir::new().unwrap();
        let store = test_store(dir.path(), None);
        let config = config_with(vec![valid_workspace(dir.path())]);

        for _ in 0..12 {
            store.save(&config).unwrap();
        }

        let backups = std::fs::read_dir(store.paths().backup_dir())
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().starts_with("config-"))
            .count();

        assert!((1..=10).contains(&backups), "backups = {backups}");
    }

    #[test]
    fn save_duplicate_ids_is_rejected() {
        let dir = TempDir::new().unwrap();
        let store = test_store(dir.path(), None);
        let workspace = valid_workspace(dir.path());
        let config = config_with(vec![workspace.clone(), workspace]);

        let error = store.save(&config).unwrap_err();
        assert!(error.to_string().contains("C_ID_DUPLICATE"));
    }

    #[test]
    fn export_import_round_trips() {
        let dir = TempDir::new().unwrap();
        let store = test_store(dir.path(), None);
        let config = config_with(vec![valid_workspace(dir.path())]);
        let export_path = dir.path().join("export.json");

        store
            .export(&config, export_path.to_string_lossy().as_ref())
            .unwrap();
        let imported = store
            .import(export_path.to_string_lossy().as_ref())
            .unwrap();

        assert_eq!(imported.workspaces.len(), 1);
        assert_eq!(imported.workspaces[0].id, "valid");
    }

    #[test]
    fn import_missing_file_reports_error() {
        let dir = TempDir::new().unwrap();
        let store = test_store(dir.path(), None);

        let error = store
            .import(dir.path().join("nope.json").to_string_lossy().as_ref())
            .unwrap_err();
        assert!(error.to_string().contains("导入文件不存在"));
    }

    #[test]
    fn legacy_config_is_migrated_without_touching_original() {
        let dir = TempDir::new().unwrap();
        let legacy_dir = TempDir::new().unwrap();
        let legacy_file = legacy_dir.path().join("config.json");
        let legacy_config = config_with(vec![valid_workspace(dir.path())]);
        std::fs::write(&legacy_file, serialize(&legacy_config).unwrap()).unwrap();

        let store = test_store(dir.path(), Some(legacy_file.clone()));
        let config = store.load().unwrap();

        assert_eq!(config.workspaces.len(), 1);
        assert!(store.paths().config_file().is_file());
        assert!(legacy_file.is_file(), "旧配置必须保持原样");
        assert!(store.legacy_migration().migrated);
        assert!(store.legacy_migration().error.is_none());
    }

    #[test]
    fn legacy_config_failure_falls_back_to_defaults() {
        let dir = TempDir::new().unwrap();
        let legacy_dir = TempDir::new().unwrap();
        let legacy_file = legacy_dir.path().join("config.json");
        std::fs::write(&legacy_file, "{ broken").unwrap();

        let store = test_store(dir.path(), Some(legacy_file));
        let config = store.load().unwrap();

        assert_eq!(config.workspaces.len(), 5);
        let state = store.legacy_migration();
        assert!(!state.migrated);
        assert!(state.error.is_some());
    }

    #[test]
    fn parses_documented_lowercase_command_types() {
        let dir = TempDir::new().unwrap();
        std::fs::write(
            dir.path().join("config.json"),
            r#"{
              "version": 1,
              "terminal": {},
              "workspaces": [{
                "id": "x", "name": "X", "workingDirectory": "C:\\x",
                "terminalTitle": "X", "shell": "pwsh",
                "commands": [
                  {"type": "executable", "fileName": ".\\a.exe"},
                  {"type": "psfunction", "command": "Start-X"}
                ]
              }]
            }"#,
        )
        .unwrap();

        let config = test_store(dir.path(), None).load().unwrap();
        assert_eq!(
            config.workspaces[0].commands[0].command_type,
            TerminalCommandType::Executable
        );
        assert_eq!(
            config.workspaces[0].commands[1].command_type,
            TerminalCommandType::PowerShellFunction
        );
    }

    #[test]
    fn show_console_round_trips() {
        let dir = TempDir::new().unwrap();
        let store = test_store(dir.path(), None);
        let mut config = config_with(vec![valid_workspace(dir.path())]);
        config.show_console = true;

        store.save(&config).unwrap();

        assert!(store.load().unwrap().show_console);
    }

    #[test]
    fn serialized_format_stays_wpf_compatible() {
        let workspace = valid_workspace(Path::new(r"C:\tmp"));
        let text = serialize(&config_with(vec![workspace])).unwrap();

        assert!(text.contains("\"workingDirectory\""));
        assert!(text.contains("\"terminalTitle\""));
        assert!(text.contains("\"logLevel\""));
        assert!(text.contains("\"showConsole\": false"));
        assert!(text.contains("\"type\": \"None\""));
        assert!(!text.contains("description"), "None 字段不应落盘");
        assert!(!text.contains("file_name"));
    }
}
