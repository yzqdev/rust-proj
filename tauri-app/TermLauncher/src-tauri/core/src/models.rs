//! 领域模型。字段命名与序列化格式与 WPF 版 `Workspace.Core.Models` 保持一致：
//! JSON 使用 camelCase 属性名、PascalCase 枚举名（`JsonStringEnumConverter` 的输出），
//! 可空字段为 null 时不落盘（`JsonIgnoreCondition.WhenWritingNull`）。

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// 配置格式版本，与 `ConfigMigrator.CurrentVersion` 对应。
pub const CURRENT_CONFIG_VERSION: i32 = 1;
pub const DEFAULT_SHELL: &str = "pwsh";
pub const DEFAULT_LOG_LEVEL: &str = "Information";

fn default_true() -> bool {
    true
}

fn default_shell() -> String {
    DEFAULT_SHELL.to_string()
}

fn default_log_level() -> String {
    DEFAULT_LOG_LEVEL.to_string()
}

fn default_config_version() -> i32 {
    CURRENT_CONFIG_VERSION
}

fn default_wt_executable() -> String {
    "wt.exe".to_string()
}

/// 工作区初始化命令类型，决定如何构造 Shell 启动参数。
///
/// 序列化保持 WPF 版的枚举名；反序列化额外兼容文档示例中的小写形式
/// （`executable` / `script` / `shell` / `psfunction`）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TerminalCommandType {
    /// 不执行初始化命令，仅打开工作目录。
    #[default]
    #[serde(rename = "None", alias = "none")]
    None,

    /// 直接启动可执行文件。
    #[serde(rename = "Executable", alias = "executable")]
    Executable,

    /// 执行 bat / cmd / ps1 等脚本文件。
    #[serde(rename = "Script", alias = "script")]
    Script,

    /// 在指定 Shell 中执行一条命令。
    #[serde(rename = "ShellCommand", alias = "shellcommand", alias = "shell")]
    ShellCommand,

    /// 调用 PowerShell Profile（或初始化脚本）中定义的函数。
    #[serde(
        rename = "PowerShellFunction",
        alias = "powershellfunction",
        alias = "psfunction"
    )]
    PowerShellFunction,
}

impl TerminalCommandType {
    /// 生成校验错误码时使用（与 WPF 版 `ToString().ToUpperInvariant()` 对齐）。
    pub fn upper_name(self) -> &'static str {
        match self {
            TerminalCommandType::None => "NONE",
            TerminalCommandType::Executable => "EXECUTABLE",
            TerminalCommandType::Script => "SCRIPT",
            TerminalCommandType::ShellCommand => "SHELLCOMMAND",
            TerminalCommandType::PowerShellFunction => "POWERSHELLFUNCTION",
        }
    }
}

/// 工作区的一条初始化命令。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalCommand {
    #[serde(rename = "type", default)]
    pub command_type: TerminalCommandType,

    /// 可执行文件或脚本路径（Executable / Script）。相对路径相对工作目录解析。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,

    /// 附加参数（Executable / Script）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arguments: Option<String>,

    /// 命令内容（ShellCommand / PowerShellFunction）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
}

/// 一个 Windows Terminal Tab 的工作区定义。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceDefinition {
    /// 唯一标识（CLI 与配置引用均使用它）。
    #[serde(default)]
    pub id: String,

    #[serde(default)]
    pub name: String,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Tab 的工作目录。
    #[serde(default)]
    pub working_directory: String,

    /// 终端 Tab 标题（也用于 Shell 内部 WindowTitle 设置）。
    #[serde(default)]
    pub terminal_title: String,

    /// Shell：pwsh / powershell / cmd。
    #[serde(default = "default_shell")]
    pub shell: String,

    /// Shell 附加启动参数（在初始化参数之前传递）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shell_arguments: Option<String>,

    #[serde(default)]
    pub commands: Vec<TerminalCommand>,

    /// 环境变量。WPF 版仅存储与编辑，不参与启动脚本（见 docs/migration.md）。
    #[serde(default)]
    pub environment_variables: BTreeMap<String, String>,

    #[serde(default = "default_true")]
    pub enabled: bool,

    /// 排序顺序，越小越靠前。
    #[serde(default)]
    pub order: i32,

    #[serde(default)]
    pub tags: Vec<String>,
}

impl WorkspaceDefinition {
    /// 标题为空时退回名称（与 WPF 版启动编排一致）。
    pub fn effective_title(&self) -> String {
        if self.terminal_title.trim().is_empty() {
            self.name.clone()
        } else {
            self.terminal_title.clone()
        }
    }

    /// Shell 为空时使用全局默认 Shell。
    pub fn effective_shell(&self, default_shell: &str) -> String {
        if self.shell.trim().is_empty() {
            default_shell.to_string()
        } else {
            self.shell.clone()
        }
    }
}

/// Windows Terminal 相关全局选项。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalOptions {
    /// wt.exe 路径。空值或纯文件名时自动定位。
    #[serde(default = "default_wt_executable")]
    pub executable: String,

    /// 默认 Shell（新建工作区未显式指定 Shell 时使用）。
    #[serde(default = "default_shell")]
    pub default_shell: String,

    /// true 时用 `wt -w 0` 复用最近的 Windows Terminal 窗口。
    #[serde(default = "default_true")]
    pub reuse_window: bool,

    /// true 时传 -NoExit / /k，命令执行完后保持终端打开。
    #[serde(default = "default_true")]
    pub keep_open: bool,
}

impl Default for TerminalOptions {
    fn default() -> Self {
        Self {
            executable: "wt.exe".to_string(),
            default_shell: DEFAULT_SHELL.to_string(),
            reuse_window: true,
            keep_open: true,
        }
    }
}

/// 配置根对象，持久化于数据目录下的 config.json。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceConfig {
    #[serde(default = "default_config_version")]
    pub version: i32,

    pub terminal: TerminalOptions,

    /// 文件日志最低级别（Trace/Debug/Information/Warning/Error/Critical）。
    #[serde(default = "default_log_level")]
    pub log_level: String,

    /// 是否显示后端调试控制台窗口。缺省 false（兼容旧配置）。
    #[serde(default)]
    pub show_console: bool,

    pub workspaces: Vec<WorkspaceDefinition>,
}

/// 校验严重性。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ValidationSeverity {
    Error,
    Warning,
}

/// 一条校验问题。code 形如 "W_DIR_MISSING"，便于程序化处理与文档化。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidationIssue {
    pub severity: ValidationSeverity,
    pub code: String,
    pub message: String,
}

impl std::fmt::Display for ValidationIssue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let severity = match self.severity {
            ValidationSeverity::Error => "错误",
            ValidationSeverity::Warning => "警告",
        };
        write!(f, "{} [{}] {}", severity, self.code, self.message)
    }
}

/// 单个工作区的校验结果。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidationReport {
    pub workspace_id: String,
    pub issues: Vec<ValidationIssue>,
    pub is_valid: bool,
}

impl ValidationReport {
    pub fn new(workspace_id: String, issues: Vec<ValidationIssue>) -> Self {
        let is_valid = !issues
            .iter()
            .any(|i| i.severity == ValidationSeverity::Error);
        Self {
            workspace_id,
            issues,
            is_valid,
        }
    }

    pub fn error_messages(&self) -> Vec<String> {
        self.issues
            .iter()
            .filter(|i| i.severity == ValidationSeverity::Error)
            .map(|i| i.message.clone())
            .collect()
    }
}

/// 整体配置校验结果（含跨工作区问题）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigValidationReport {
    pub global_issues: Vec<ValidationIssue>,
    pub workspaces: Vec<ValidationReport>,
    pub is_valid: bool,
}

impl ConfigValidationReport {
    pub fn build(global_issues: Vec<ValidationIssue>, workspaces: Vec<ValidationReport>) -> Self {
        let is_valid = !global_issues
            .iter()
            .any(|i| i.severity == ValidationSeverity::Error)
            && workspaces.iter().all(|w| w.is_valid);
        Self {
            global_issues,
            workspaces,
            is_valid,
        }
    }
}

/// 一次启动操作中每个工作区的结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchEntry {
    pub workspace_id: String,
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    pub issues: Vec<ValidationIssue>,
}

/// 一次启动操作的整体结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchResult {
    pub success: bool,
    pub started_count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub entries: Vec<LaunchEntry>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terminal_arguments: Option<Vec<String>>,
}

/// 运行期信息（设置页展示）。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeInfo {
    pub data_dir: String,
    pub config_path: String,
    pub backup_dir: String,
    pub log_dir: String,
    pub legacy_config_path: String,
    pub legacy_config_migrated: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legacy_migration_error: Option<String>,
    pub wt_available: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wt_path: Option<String>,
    pub version: String,
    pub current_dir: String,
}

/// 界面日志条目。seq 用于前端在“历史 + 实时事件”之间去重。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub seq: u64,
    pub time: String,
    pub level: String,
    pub message: String,
}
