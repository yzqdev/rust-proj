import type {
  TerminalCommand,
  TerminalCommandType,
  ValidationReport,
} from "../types";

export const COMMAND_TYPE_LABELS: Record<TerminalCommandType, string> = {
  None: "不执行（仅打开目录）",
  Executable: "可执行文件",
  Script: "脚本（bat / cmd / ps1）",
  ShellCommand: "Shell 命令",
  PowerShellFunction: "PowerShell 函数",
};

export const COMMAND_TYPE_SHORT_LABELS: Record<TerminalCommandType, string> = {
  None: "无命令",
  Executable: "可执行文件",
  Script: "脚本",
  ShellCommand: "Shell 命令",
  PowerShellFunction: "PS 函数",
};

/** 与 WPF 版 WorkspaceItemViewModel.DisplayCommand 一致。 */
export function displayCommand(commands: TerminalCommand[]): string {
  if (commands.length === 0) {
    return "（无命令）";
  }

  return commands
    .map((command) => {
      switch (command.type) {
        case "None":
          return "（无命令）";
        case "Executable":
        case "Script": {
          const fileName = command.fileName ?? "";
          const args = command.arguments?.trim() ?? "";
          return `[${command.type}] ${`${fileName} ${args}`.trimEnd()}`;
        }
        default:
          return `[${command.type}] ${command.command ?? ""}`;
      }
    })
    .join(" && ");
}

export type StatusTone = "ok" | "warn" | "error" | "pending";

export interface WorkspaceStatus {
  tone: StatusTone;
  text: string;
}

/** 与 WPF 版列表状态列一致：通过 / 通过（有警告）/ 未通过：前两条错误。 */
export function describeValidation(
  report: ValidationReport | undefined,
): WorkspaceStatus {
  if (!report) {
    return { tone: "pending", text: "未校验" };
  }

  if (report.isValid) {
    return report.issues.length > 0
      ? { tone: "warn", text: "通过（有警告）" }
      : { tone: "ok", text: "通过" };
  }

  const messages = report.issues
    .filter((issue) => issue.severity === "Error")
    .slice(0, 2)
    .map((issue) => issue.message);

  return { tone: "error", text: `未通过：${messages.join("；")}` };
}

/** 编辑弹窗的校验提示文本。 */
export function formatValidationMessage(report: ValidationReport): string {
  if (!report.isValid) {
    const messages = report.issues
      .filter((issue) => issue.severity === "Error")
      .map((issue) => issue.message);
    return `校验未通过：${messages.join("；")}`;
  }

  return report.issues.length > 0 ? "校验通过。（存在警告）" : "校验通过。";
}

export function warningMessages(report: ValidationReport): string[] {
  return report.issues
    .filter((issue) => issue.severity === "Warning")
    .map((issue) => `[${issue.code}] ${issue.message}`);
}
