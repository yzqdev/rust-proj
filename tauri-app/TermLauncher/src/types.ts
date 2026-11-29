// 与 Rust（term launcher core）模型一一对应的前端类型。
// 注意：Rust 侧 Option::None 字段被省略，因此可选字段使用 `?`。

export type TerminalCommandType =
  | "None"
  | "Executable"
  | "Script"
  | "ShellCommand"
  | "PowerShellFunction";

export interface TerminalCommand {
  type: TerminalCommandType;
  fileName?: string;
  arguments?: string;
  command?: string;
}

export interface WorkspaceDefinition {
  id: string;
  name: string;
  description?: string;
  workingDirectory: string;
  terminalTitle: string;
  shell: string;
  shellArguments?: string;
  commands: TerminalCommand[];
  environmentVariables: Record<string, string>;
  enabled: boolean;
  order: number;
  tags: string[];
}

export interface TerminalOptions {
  executable: string;
  defaultShell: string;
  reuseWindow: boolean;
  keepOpen: boolean;
}

export interface WorkspaceConfig {
  version: number;
  terminal: TerminalOptions;
  logLevel: string;
  /** 是否显示后端调试控制台窗口（保存设置后立即生效）。 */
  showConsole: boolean;
  workspaces: WorkspaceDefinition[];
}

export type ValidationSeverity = "Error" | "Warning";

export interface ValidationIssue {
  severity: ValidationSeverity;
  code: string;
  message: string;
}

export interface ValidationReport {
  workspaceId: string;
  issues: ValidationIssue[];
  isValid: boolean;
}

export interface ConfigValidationReport {
  globalIssues: ValidationIssue[];
  workspaces: ValidationReport[];
  isValid: boolean;
}

export interface LaunchEntry {
  workspaceId: string;
  success: boolean;
  message?: string;
  issues: ValidationIssue[];
}

export interface LaunchResult {
  success: boolean;
  startedCount: number;
  error?: string;
  entries: LaunchEntry[];
  terminalArguments?: string[];
}

export interface TerminalAvailability {
  isAvailable: boolean;
  executablePath?: string;
  reason?: string;
}

export interface RuntimeInfo {
  dataDir: string;
  configPath: string;
  backupDir: string;
  logDir: string;
  legacyConfigPath: string;
  legacyConfigMigrated: boolean;
  legacyMigrationError?: string;
  wtAvailable: boolean;
  wtPath?: string;
  version: string;
  currentDir: string;
}

export interface LogEntry {
  seq: number;
  time: string;
  level: string;
  message: string;
}

export const LOG_LEVELS = [
  "Trace",
  "Debug",
  "Information",
  "Warning",
  "Error",
  "Critical",
] as const;

export const SHELLS = ["pwsh", "powershell", "cmd"] as const;

export const COMMAND_TYPES: TerminalCommandType[] = [
  "None",
  "Executable",
  "Script",
  "ShellCommand",
  "PowerShellFunction",
];
