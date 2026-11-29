import { invoke } from "@tauri-apps/api/core";
import type {
  ConfigValidationReport,
  LaunchResult,
  LogEntry,
  RuntimeInfo,
  TerminalAvailability,
  ValidationReport,
  WorkspaceConfig,
  WorkspaceDefinition,
} from "../types";

/** Tauri Command 封装：所有系统级操作均由 Rust 后端执行。 */
export const api = {
  getRuntimeInfo: () => invoke<RuntimeInfo>("get_runtime_info"),

  checkTerminalAvailability: (executable?: string | null) =>
    invoke<TerminalAvailability>("check_terminal_availability", {
      executable: executable?.trim() ? executable : null,
    }),

  getConfig: () => invoke<WorkspaceConfig>("get_config"),

  getWorkspaces: () => invoke<WorkspaceDefinition[]>("get_workspaces"),

  saveConfig: (config: WorkspaceConfig) =>
    invoke<void>("save_config", { config }),

  validateWorkspace: (workspace: WorkspaceDefinition) =>
    invoke<ValidationReport>("validate_workspace", { workspace }),

  validateConfig: () => invoke<ConfigValidationReport>("validate_config"),

  startWorkspaces: (ids: string[], force = false) =>
    invoke<LaunchResult>("start_workspaces", { ids, force }),

  startAllEnabled: (force = false) =>
    invoke<LaunchResult>("start_all_enabled", { force }),

  exportConfig: (targetPath: string) =>
    invoke<void>("export_config", { targetPath }),

  importConfig: (sourcePath: string) =>
    invoke<WorkspaceConfig>("import_config", { sourcePath }),

  openDirectory: (path: string) => invoke<void>("open_directory", { path }),

  getLogs: () => invoke<LogEntry[]>("get_logs"),

  clearLogs: () => invoke<void>("clear_logs"),
};

/** Tauri 命令的 Err 值是后端序列化后的字符串。 */
export function errorMessage(error: unknown): string {
  if (typeof error === "string") {
    return error;
  }

  if (error instanceof Error) {
    return error.message;
  }

  if (error === null || error === undefined) {
    return "未知错误";
  }

  return String(error);
}
