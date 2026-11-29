//! 工作区启动编排：加载配置 → 过滤启用 → 校验 → 投影 Tab → 一次性启动。
//! WPF 版 `WorkspaceService` 的等价实现。

use crate::config::ConfigStore;
use crate::errors::AppError;
use crate::logging::Logger;
use crate::models::{
    ConfigValidationReport, LaunchEntry, LaunchResult, TerminalOptions, ValidationReport,
    WorkspaceConfig, WorkspaceDefinition,
};
use crate::terminal::{TerminalAvailability, TerminalLauncher, TerminalTabSpec, open_directory};
use crate::validation::WorkspaceValidator;
use std::sync::Arc;

pub struct WorkspaceService {
    store: Arc<ConfigStore>,
    terminal: Arc<dyn TerminalLauncher>,
    validator: Arc<WorkspaceValidator>,
    logger: Arc<Logger>,
}

impl WorkspaceService {
    pub fn new(
        store: Arc<ConfigStore>,
        terminal: Arc<dyn TerminalLauncher>,
        validator: Arc<WorkspaceValidator>,
        logger: Arc<Logger>,
    ) -> Self {
        Self {
            store,
            terminal,
            validator,
            logger,
        }
    }

    pub fn get_config(&self) -> Result<WorkspaceConfig, AppError> {
        self.store.load()
    }

    /// 按 Order 升序、Id 升序返回工作区。
    pub fn get_workspaces(&self) -> Result<Vec<WorkspaceDefinition>, AppError> {
        let config = self.store.load()?;
        Ok(order_workspaces(config.workspaces))
    }

    /// 启动指定 Id 的多个工作区；不存在的 Id 记为失败条目。
    pub fn start_workspaces(&self, ids: &[String], force: bool) -> Result<LaunchResult, AppError> {
        let config = self.store.load()?;
        let mut targets: Vec<WorkspaceDefinition> = Vec::new();
        let mut missing: Vec<LaunchEntry> = Vec::new();

        for id in ids {
            match find_workspace(&config.workspaces, id) {
                Some(workspace) => targets.push(workspace.clone()),
                None => missing.push(LaunchEntry {
                    workspace_id: id.clone(),
                    success: false,
                    message: Some(format!("未找到工作区：{id}")),
                    issues: Vec::new(),
                }),
            }
        }

        Ok(self.start_core(targets, config.terminal, force, missing))
    }

    /// 启动全部启用的工作区，按 Order 排序。
    pub fn start_all_enabled(&self, force: bool) -> Result<LaunchResult, AppError> {
        let config = self.store.load()?;
        let targets: Vec<WorkspaceDefinition> = config
            .workspaces
            .iter()
            .filter(|w| w.enabled)
            .cloned()
            .collect();

        if targets.is_empty() {
            return Ok(LaunchResult {
                success: false,
                started_count: 0,
                error: Some("没有已启用的工作区，请检查工作区列表或设置页面。".to_string()),
                entries: Vec::new(),
                terminal_arguments: None,
            });
        }

        Ok(self.start_core(targets, config.terminal, force, Vec::new()))
    }

    pub fn save_config(&self, config: &WorkspaceConfig) -> Result<(), AppError> {
        self.store.save(config)?;
        // 与 WPF 版一致：保存设置后立即调整文件日志级别，无需重启。
        self.logger.set_level_from_str(&config.log_level);
        // 控制台窗口开关同样即时生效。
        self.logger.set_console_visible(config.show_console);
        if config.show_console {
            self.logger.info(
                "Application",
                "调试控制台已开启，后续日志将同步输出到该窗口。",
            );
        }
        Ok(())
    }

    pub fn export_config(&self, target_path: &str) -> Result<(), AppError> {
        let config = self.store.load()?;
        self.store.export(&config, target_path)
    }

    /// 导入配置并立即落盘（覆盖前自动备份）。
    pub fn import_config(&self, source_path: &str) -> Result<WorkspaceConfig, AppError> {
        let config = self.store.import(source_path)?;
        self.store.save(&config)?;
        self.logger
            .info("WorkspaceService", format!("配置已导入：{source_path}"));
        Ok(config)
    }

    pub fn open_directory(&self, path: &str) -> Result<(), AppError> {
        open_directory(path)
    }

    /// 单个工作区校验（编辑弹窗与列表状态列使用）。
    pub fn validate_workspace(&self, workspace: &WorkspaceDefinition) -> ValidationReport {
        self.validator.validate(workspace)
    }

    /// 当前配置的整体校验（含跨工作区问题）。
    pub fn validate_current_config(&self) -> Result<ConfigValidationReport, AppError> {
        let config = self.store.load()?;
        Ok(self.validator.validate_config(&config))
    }

    pub fn check_availability(&self, executable_override: Option<&str>) -> TerminalAvailability {
        self.terminal.check_availability(executable_override)
    }

    fn start_core(
        &self,
        targets: Vec<WorkspaceDefinition>,
        terminal_options: TerminalOptions,
        force: bool,
        preset_entries: Vec<LaunchEntry>,
    ) -> LaunchResult {
        let mut entries = preset_entries;
        let mut tabs: Vec<TerminalTabSpec> = Vec::new();
        let mut launched: Vec<WorkspaceDefinition> = Vec::new();

        for workspace in order_workspaces(targets) {
            if !workspace.enabled {
                entries.push(LaunchEntry {
                    workspace_id: workspace.id.clone(),
                    success: false,
                    message: Some("工作区已禁用，未启动。".to_string()),
                    issues: Vec::new(),
                });
                continue;
            }

            let report = self.validator.validate(&workspace);

            if !report.is_valid && !force {
                self.logger.warn(
                    "WorkspaceService",
                    format!(
                        "工作区 {} 校验未通过，已跳过：{}",
                        workspace.id,
                        report.error_messages().join("；")
                    ),
                );
                entries.push(LaunchEntry {
                    workspace_id: workspace.id.clone(),
                    success: false,
                    message: Some("校验未通过，已跳过。".to_string()),
                    issues: report.issues.clone(),
                });
                continue;
            }

            tabs.push(TerminalTabSpec {
                title: workspace.effective_title(),
                working_directory: workspace.working_directory.clone(),
                shell: workspace.effective_shell(&terminal_options.default_shell),
                shell_arguments: workspace.shell_arguments.clone(),
                commands: workspace.commands.clone(),
            });
            launched.push(workspace);
        }

        if tabs.is_empty() {
            return LaunchResult {
                success: false,
                started_count: 0,
                error: Some("没有任何可启动的工作区。".to_string()),
                entries,
                terminal_arguments: None,
            };
        }

        let launch = self.terminal.launch(&tabs, &terminal_options);

        if !launch.success {
            let message = launch
                .error
                .clone()
                .unwrap_or_else(|| "启动失败。".to_string());
            self.logger.error(
                "WorkspaceService",
                format!("Windows Terminal 启动失败：{message}"),
            );

            entries.extend(launched.iter().map(|workspace| LaunchEntry {
                workspace_id: workspace.id.clone(),
                success: false,
                message: Some(format!("启动失败：{message}")),
                issues: Vec::new(),
            }));

            return LaunchResult {
                success: false,
                started_count: 0,
                error: Some(message),
                entries,
                terminal_arguments: Some(launch.arguments),
            };
        }

        self.logger.info(
            "WorkspaceService",
            format!(
                "已启动 {} 个工作区 Tab（参数 {}）",
                launched.len(),
                launch.arguments.join(" ")
            ),
        );

        entries.extend(launched.iter().map(|workspace| LaunchEntry {
            workspace_id: workspace.id.clone(),
            success: true,
            message: Some("已启动。".to_string()),
            issues: Vec::new(),
        }));

        LaunchResult {
            success: true,
            started_count: launched.len(),
            error: None,
            entries,
            terminal_arguments: Some(launch.arguments),
        }
    }
}

fn find_workspace<'a>(
    workspaces: &'a [WorkspaceDefinition],
    id: &str,
) -> Option<&'a WorkspaceDefinition> {
    workspaces
        .iter()
        .find(|workspace| workspace.id.eq_ignore_ascii_case(id))
}

fn order_workspaces(mut workspaces: Vec<WorkspaceDefinition>) -> Vec<WorkspaceDefinition> {
    workspaces.sort_by(|a, b| {
        a.order
            .cmp(&b.order)
            .then_with(|| a.id.to_lowercase().cmp(&b.id.to_lowercase()))
    });
    workspaces
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ConfigStore;
    use crate::logging::LogLevel;
    use crate::models::{TerminalCommand, TerminalCommandType, ValidationReport};
    use crate::paths::AppPaths;
    use crate::terminal::TerminalLaunchResult;
    use std::path::Path;
    use std::sync::Mutex;
    use tempfile::TempDir;

    struct FakeLauncher {
        calls: Mutex<Vec<(Vec<TerminalTabSpec>, TerminalOptions)>>,
        next_result: Mutex<Option<TerminalLaunchResult>>,
    }

    impl FakeLauncher {
        fn new() -> Arc<Self> {
            Arc::new(Self {
                calls: Mutex::new(Vec::new()),
                next_result: Mutex::new(None),
            })
        }

        fn call_count(&self) -> usize {
            self.calls.lock().unwrap().len()
        }

        fn set_result(&self, result: TerminalLaunchResult) {
            *self.next_result.lock().unwrap() = Some(result);
        }
    }

    impl TerminalLauncher for FakeLauncher {
        fn launch(
            &self,
            tabs: &[TerminalTabSpec],
            options: &TerminalOptions,
        ) -> TerminalLaunchResult {
            self.calls
                .lock()
                .unwrap()
                .push((tabs.to_vec(), options.clone()));

            self.next_result
                .lock()
                .unwrap()
                .take()
                .unwrap_or(TerminalLaunchResult {
                    success: true,
                    executable_path: Some("wt.exe".to_string()),
                    process_id: Some(1234),
                    exit_code: Some(0),
                    error: None,
                    arguments: vec!["new-tab".to_string()],
                })
        }

        fn check_availability(&self, _executable_override: Option<&str>) -> TerminalAvailability {
            TerminalAvailability {
                is_available: true,
                executable_path: Some("wt.exe".to_string()),
                reason: None,
            }
        }
    }

    struct Fixture {
        _dir: TempDir,
        store: Arc<ConfigStore>,
        validator: Arc<WorkspaceValidator>,
        logger: Arc<Logger>,
        launcher: Arc<FakeLauncher>,
    }

    fn fixture() -> Fixture {
        let dir = TempDir::new().unwrap();
        let logger = Arc::new(Logger::new(
            dir.path().join("logs"),
            LogLevel::Information,
            None,
        ));
        let validator = Arc::new(WorkspaceValidator::new(None));
        let store = Arc::new(ConfigStore::new(
            AppPaths::custom(dir.path().to_path_buf(), None),
            logger.clone(),
            validator.clone(),
        ));
        let launcher = FakeLauncher::new();
        Fixture {
            _dir: dir,
            store,
            validator,
            logger,
            launcher,
        }
    }

    fn service(fixture: &Fixture) -> WorkspaceService {
        WorkspaceService::new(
            fixture.store.clone(),
            fixture.launcher.clone(),
            fixture.validator.clone(),
            fixture.logger.clone(),
        )
    }

    fn workspace(dir: &Path, id: &str, order: i32, enabled: bool) -> WorkspaceDefinition {
        WorkspaceDefinition {
            id: id.to_string(),
            name: id.to_string(),
            description: None,
            working_directory: dir.to_string_lossy().to_string(),
            terminal_title: id.to_string(),
            shell: "pwsh".to_string(),
            shell_arguments: None,
            commands: vec![TerminalCommand {
                command_type: TerminalCommandType::None,
                ..Default::default()
            }],
            environment_variables: Default::default(),
            enabled,
            order,
            tags: Vec::new(),
        }
    }

    fn write_config(store: &ConfigStore, workspaces: Vec<WorkspaceDefinition>) {
        let config = WorkspaceConfig {
            version: 1,
            terminal: Default::default(),
            log_level: "Information".to_string(),
            show_console: false,
            workspaces,
        };
        std::fs::write(
            store.paths().config_file(),
            serde_json::to_string_pretty(&config).unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn start_all_enabled_skips_disabled_and_orders() {
        let fixture = fixture();
        std::fs::create_dir_all(store_parent(&fixture)).unwrap();
        write_config(
            &fixture.store,
            vec![
                workspace(fixture._dir.path(), "second", 2, true),
                workspace(fixture._dir.path(), "first", 1, true),
                workspace(fixture._dir.path(), "disabled", 3, false),
            ],
        );

        let result = service(&fixture).start_all_enabled(false).unwrap();

        assert!(result.success);
        assert_eq!(result.started_count, 2);
        assert_eq!(fixture.launcher.call_count(), 1);
        let calls = fixture.launcher.calls.lock().unwrap();
        let titles: Vec<&str> = calls[0].0.iter().map(|t| t.title.as_str()).collect();
        assert_eq!(titles, vec!["first", "second"]);
    }

    fn store_parent(fixture: &Fixture) -> std::path::PathBuf {
        fixture
            .store
            .paths()
            .config_file()
            .parent()
            .unwrap()
            .to_path_buf()
    }

    #[test]
    fn missing_id_is_failure_entry() {
        let fixture = fixture();
        std::fs::create_dir_all(store_parent(&fixture)).unwrap();
        write_config(
            &fixture.store,
            vec![workspace(fixture._dir.path(), "first", 1, true)],
        );

        let result = service(&fixture)
            .start_workspaces(&["first".to_string(), "ghost".to_string()], false)
            .unwrap();

        let ghost = result
            .entries
            .iter()
            .find(|e| e.workspace_id == "ghost")
            .expect("ghost entry");
        assert!(!ghost.success);
        assert!(
            ghost
                .message
                .as_deref()
                .unwrap_or_default()
                .contains("未找到")
        );
    }

    #[test]
    fn missing_directory_blocks_start() {
        let fixture = fixture();
        std::fs::create_dir_all(store_parent(&fixture)).unwrap();
        write_config(
            &fixture.store,
            vec![workspace(Path::new(r"Z:\missing\dir"), "first", 1, true)],
        );

        let result = service(&fixture)
            .start_workspaces(&["first".to_string()], false)
            .unwrap();

        assert!(!result.success);
        assert_eq!(fixture.launcher.call_count(), 0);
        assert!(
            result.entries[0]
                .message
                .as_deref()
                .unwrap()
                .contains("校验")
        );
        assert!(!result.entries[0].issues.is_empty());
    }

    #[test]
    fn force_starts_invalid_workspace() {
        let fixture = fixture();
        std::fs::create_dir_all(store_parent(&fixture)).unwrap();
        write_config(
            &fixture.store,
            vec![workspace(Path::new(r"Z:\missing\dir"), "first", 1, true)],
        );

        let result = service(&fixture)
            .start_workspaces(&["first".to_string()], true)
            .unwrap();

        assert!(result.success);
        assert_eq!(fixture.launcher.call_count(), 1);
    }

    #[test]
    fn terminal_failure_marks_entries_failed() {
        let fixture = fixture();
        std::fs::create_dir_all(store_parent(&fixture)).unwrap();
        write_config(
            &fixture.store,
            vec![workspace(fixture._dir.path(), "first", 1, true)],
        );
        fixture.launcher.set_result(TerminalLaunchResult {
            success: false,
            executable_path: None,
            process_id: None,
            exit_code: None,
            error: Some("未找到 wt.exe".to_string()),
            arguments: Vec::new(),
        });

        let result = service(&fixture).start_all_enabled(false).unwrap();

        assert!(!result.success);
        assert_eq!(result.started_count, 0);
        assert!(
            result
                .error
                .as_deref()
                .unwrap_or_default()
                .contains("wt.exe")
        );
        assert!(result.entries.iter().all(|e| !e.success));
    }

    #[test]
    fn save_config_persists() {
        let fixture = fixture();
        std::fs::create_dir_all(store_parent(&fixture)).unwrap();
        let config = WorkspaceConfig {
            version: 1,
            terminal: Default::default(),
            log_level: "Information".to_string(),
            show_console: false,
            workspaces: vec![workspace(fixture._dir.path(), "saved", 1, true)],
        };

        service(&fixture).save_config(&config).unwrap();

        let loaded = fixture.store.load().unwrap();
        assert_eq!(loaded.workspaces.len(), 1);
        assert_eq!(loaded.workspaces[0].id, "saved");
    }

    #[test]
    fn empty_enabled_list_reports_error() {
        let fixture = fixture();
        std::fs::create_dir_all(store_parent(&fixture)).unwrap();
        write_config(
            &fixture.store,
            vec![workspace(fixture._dir.path(), "off", 1, false)],
        );

        let result = service(&fixture).start_all_enabled(false).unwrap();
        assert!(!result.success);
        assert!(result.error.as_deref().unwrap().contains("没有已启用"));
    }

    #[test]
    fn validation_report_is_available_for_ui_rows() {
        let fixture = fixture();
        let report: ValidationReport =
            fixture
                .validator
                .validate(&workspace(fixture._dir.path(), "x", 1, true));
        assert!(report.is_valid);
    }
}
