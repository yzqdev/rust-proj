//! 工作区与配置校验。目录 / Shell 问题为 Error（阻断启动），文件缺失为 Warning
//! （启动后终端内可见错误）。错误码与 WPF 版保持一致，便于对照文档与排查。

use crate::models::{
    ConfigValidationReport, TerminalCommand, TerminalCommandType, ValidationIssue,
    ValidationReport, ValidationSeverity, WorkspaceConfig, WorkspaceDefinition,
};
use crate::platform::ShellLocator;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub struct WorkspaceValidator {
    shell_locator: Option<Arc<dyn ShellLocator>>,
}

impl WorkspaceValidator {
    pub fn new(shell_locator: Option<Arc<dyn ShellLocator>>) -> Self {
        Self { shell_locator }
    }

    pub fn validate(&self, workspace: &WorkspaceDefinition) -> ValidationReport {
        let mut issues: Vec<ValidationIssue> = Vec::new();

        if workspace.id.trim().is_empty() {
            issues.push(error("W_ID_EMPTY", "工作区 Id 不能为空。"));
        }

        if workspace.name.trim().is_empty() {
            issues.push(error("W_NAME_EMPTY", "工作区名称不能为空。"));
        }

        if workspace.terminal_title.trim().is_empty() {
            issues.push(warning(
                "W_TITLE_EMPTY",
                "终端标题为空，将退回使用工作区名称。",
            ));
        }

        self.validate_working_directory(workspace, &mut issues);
        self.validate_shell(workspace, &mut issues);

        if workspace.commands.is_empty() {
            issues.push(warning(
                "W_NO_COMMAND",
                "未配置初始化命令，Tab 仅打开工作目录。",
            ));
        }

        for command in &workspace.commands {
            validate_command(workspace, command, &mut issues);
        }

        if workspace
            .environment_variables
            .keys()
            .any(|key| key.trim().is_empty())
        {
            issues.push(warning(
                "W_ENV_EMPTY_KEY",
                "存在名称为空的环境变量条目，将被忽略。",
            ));
        }

        ValidationReport::new(workspace.id.clone(), issues)
    }

    pub fn validate_config(&self, config: &WorkspaceConfig) -> ConfigValidationReport {
        let mut global: Vec<ValidationIssue> = Vec::new();

        let mut id_counts: std::collections::HashMap<String, usize> =
            std::collections::HashMap::new();
        for workspace in &config.workspaces {
            *id_counts.entry(workspace.id.to_lowercase()).or_insert(0) += 1;
        }

        let mut duplicate_ids: Vec<&String> = id_counts
            .iter()
            .filter(|(_, count)| **count > 1)
            .map(|(id, _)| id)
            .collect();
        duplicate_ids.sort();

        for id in duplicate_ids {
            global.push(error(
                "C_ID_DUPLICATE",
                format!("存在重复的工作区 Id：{id}"),
            ));
        }

        let mut order_counts: std::collections::BTreeMap<i32, usize> =
            std::collections::BTreeMap::new();
        for workspace in &config.workspaces {
            *order_counts.entry(workspace.order).or_insert(0) += 1;
        }

        for (order, count) in order_counts {
            if count > 1 {
                global.push(warning(
                    "C_ORDER_DUPLICATE",
                    format!("多个工作区使用相同排序值 {order}，启动顺序不确定。"),
                ));
            }
        }

        let workspaces = config
            .workspaces
            .iter()
            .map(|workspace| self.validate(workspace))
            .collect();

        ConfigValidationReport::build(global, workspaces)
    }

    fn validate_working_directory(
        &self,
        workspace: &WorkspaceDefinition,
        issues: &mut Vec<ValidationIssue>,
    ) {
        let directory = workspace.working_directory.trim();

        if directory.is_empty() {
            issues.push(error("W_DIR_EMPTY", "工作目录未配置。"));
            return;
        }

        if !Path::new(directory).is_absolute() {
            issues.push(error(
                "W_DIR_NOT_ABSOLUTE",
                format!("工作目录必须是绝对路径：{directory}"),
            ));
            return;
        }

        if !Path::new(directory).is_dir() {
            issues.push(error(
                "W_DIR_MISSING",
                format!("工作目录不存在：{directory}"),
            ));
        }
    }

    fn validate_shell(&self, workspace: &WorkspaceDefinition, issues: &mut Vec<ValidationIssue>) {
        if workspace.shell.trim().is_empty() {
            issues.push(error(
                "W_SHELL_EMPTY",
                "Shell 未配置（pwsh / powershell / cmd）。",
            ));
            return;
        }

        let Some(locator) = &self.shell_locator else {
            return;
        };

        if locator.resolve(&workspace.shell).is_none() {
            issues.push(error(
                "W_SHELL_MISSING",
                format!("系统上未找到 Shell：{}", workspace.shell),
            ));
        }
    }
}

fn validate_command(
    workspace: &WorkspaceDefinition,
    command: &TerminalCommand,
    issues: &mut Vec<ValidationIssue>,
) {
    match command.command_type {
        TerminalCommandType::None => {}

        TerminalCommandType::Executable | TerminalCommandType::Script => {
            let file_name = command.file_name.as_deref().unwrap_or_default();

            if file_name.trim().is_empty() {
                issues.push(error(
                    &format!("W_{}_NO_FILE", command.command_type.upper_name()),
                    "命令类型要求提供文件路径，但 FileName 为空。",
                ));
                return;
            }

            let path = resolve_command_path(&workspace.working_directory, file_name);
            if !path.is_file() {
                let code = if command.command_type == TerminalCommandType::Script {
                    "W_SCRIPT_MISSING"
                } else {
                    "W_EXE_MISSING"
                };
                issues.push(warning(code, format!("文件不存在：{}", path.display())));
            }
        }

        TerminalCommandType::ShellCommand | TerminalCommandType::PowerShellFunction => {
            let content = command.command.as_deref().unwrap_or_default();

            if content.trim().is_empty() {
                issues.push(error(
                    &format!("W_{}_EMPTY", command.command_type.upper_name()),
                    "命令类型要求提供命令内容，但 Command 为空。",
                ));
                return;
            }

            if command.command_type == TerminalCommandType::PowerShellFunction
                && workspace.shell.to_ascii_lowercase().starts_with("cmd")
            {
                issues.push(warning(
                    "W_PS_FUNC_IN_CMD",
                    "PowerShell 函数在 cmd Shell 下无法执行，请改用 pwsh。",
                ));
            }
        }
    }
}

fn resolve_command_path(working_directory: &str, file_name: &str) -> PathBuf {
    let path = Path::new(file_name);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        Path::new(working_directory).join(path)
    }
}

fn error(code: &str, message: impl Into<String>) -> ValidationIssue {
    ValidationIssue {
        severity: ValidationSeverity::Error,
        code: code.to_string(),
        message: message.into(),
    }
}

fn warning(code: &str, message: impl Into<String>) -> ValidationIssue {
    ValidationIssue {
        severity: ValidationSeverity::Warning,
        code: code.to_string(),
        message: message.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    struct FakeShellLocator(Option<PathBuf>);

    impl ShellLocator for FakeShellLocator {
        fn resolve(&self, _shell_name: &str) -> Option<PathBuf> {
            self.0.clone()
        }
    }

    fn validator(shell: Option<&str>) -> WorkspaceValidator {
        WorkspaceValidator::new(Some(Arc::new(FakeShellLocator(shell.map(PathBuf::from)))))
    }

    fn valid_workspace(dir: &str) -> WorkspaceDefinition {
        WorkspaceDefinition {
            id: "first".to_string(),
            name: "First".to_string(),
            description: None,
            working_directory: dir.to_string(),
            terminal_title: "First".to_string(),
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

    #[test]
    fn valid_workspace_passes() {
        let report = validator(Some("C:\\pwsh.exe"))
            .validate(&valid_workspace(&std::env::temp_dir().to_string_lossy()));
        assert!(report.is_valid);
    }

    #[test]
    fn missing_directory_is_error() {
        let report = validator(Some("C:\\pwsh.exe"))
            .validate(&valid_workspace(r"Z:\definitely\not\existing"));
        assert!(!report.is_valid);
        assert!(
            report
                .issues
                .iter()
                .any(|i| i.code == "W_DIR_MISSING" && i.severity == ValidationSeverity::Error)
        );
    }

    #[test]
    fn relative_directory_is_error() {
        let mut workspace = valid_workspace(r"relative\dir");
        workspace.working_directory = r"relative\dir".to_string();
        let report = validator(Some("C:\\pwsh.exe")).validate(&workspace);
        assert!(report.issues.iter().any(|i| i.code == "W_DIR_NOT_ABSOLUTE"));
    }

    #[test]
    fn missing_script_is_warning() {
        let mut workspace = valid_workspace(&std::env::temp_dir().to_string_lossy());
        workspace.commands = vec![TerminalCommand {
            command_type: TerminalCommandType::Script,
            file_name: Some(r".\no-such-file.bat".to_string()),
            arguments: None,
            command: None,
        }];
        let report = validator(Some("C:\\pwsh.exe")).validate(&workspace);
        assert!(report.is_valid);
        assert!(
            report
                .issues
                .iter()
                .any(|i| i.code == "W_SCRIPT_MISSING" && i.severity == ValidationSeverity::Warning)
        );
    }

    #[test]
    fn powershell_function_in_cmd_is_warning() {
        let mut workspace = valid_workspace(&std::env::temp_dir().to_string_lossy());
        workspace.shell = "cmd".to_string();
        workspace.commands = vec![TerminalCommand {
            command_type: TerminalCommandType::PowerShellFunction,
            file_name: None,
            arguments: None,
            command: Some("Start-CrawlerDouyin".to_string()),
        }];
        let report = validator(Some("C:\\cmd.exe")).validate(&workspace);
        assert!(report.is_valid);
        assert!(report.issues.iter().any(|i| i.code == "W_PS_FUNC_IN_CMD"));
    }

    #[test]
    fn executable_without_file_name_is_error() {
        let mut workspace = valid_workspace(&std::env::temp_dir().to_string_lossy());
        workspace.commands = vec![TerminalCommand {
            command_type: TerminalCommandType::Executable,
            ..Default::default()
        }];
        let report = validator(Some("C:\\pwsh.exe")).validate(&workspace);
        assert!(!report.is_valid);
        assert!(
            report
                .issues
                .iter()
                .any(|i| i.code == "W_EXECUTABLE_NO_FILE")
        );
    }

    #[test]
    fn missing_shell_is_error() {
        let report =
            validator(None).validate(&valid_workspace(&std::env::temp_dir().to_string_lossy()));
        assert!(!report.is_valid);
        assert!(report.issues.iter().any(|i| i.code == "W_SHELL_MISSING"));
    }

    #[test]
    fn empty_id_is_error() {
        let mut workspace = valid_workspace(&std::env::temp_dir().to_string_lossy());
        workspace.id = String::new();
        assert!(
            !validator(Some("C:\\pwsh.exe"))
                .validate(&workspace)
                .is_valid
        );
    }

    #[test]
    fn duplicate_ids_is_global_error() {
        let config = WorkspaceConfig {
            version: 1,
            terminal: Default::default(),
            log_level: "Information".to_string(),
            show_console: false,
            workspaces: vec![
                valid_workspace(&std::env::temp_dir().to_string_lossy()),
                WorkspaceDefinition {
                    order: 2,
                    ..valid_workspace(&std::env::temp_dir().to_string_lossy())
                },
            ],
        };

        let report = validator(Some("C:\\pwsh.exe")).validate_config(&config);
        assert!(!report.is_valid);
        assert!(
            report
                .global_issues
                .iter()
                .any(|i| i.code == "C_ID_DUPLICATE")
        );
    }
}
