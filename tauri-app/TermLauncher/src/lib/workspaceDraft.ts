import type {
  TerminalCommand,
  TerminalCommandType,
  WorkspaceConfig,
  WorkspaceDefinition,
} from "../types";

export interface CommandDraft {
  uid: number;
  type: TerminalCommandType;
  fileName: string;
  arguments: string;
  command: string;
}

export interface EnvDraft {
  uid: number;
  key: string;
  value: string;
}

export interface WorkspaceDraft {
  originalId: string | null;
  id: string;
  name: string;
  description: string;
  workingDirectory: string;
  terminalTitle: string;
  shell: string;
  shellArguments: string;
  enabled: boolean;
  order: number;
  tags: string;
  commands: CommandDraft[];
  environmentVariables: EnvDraft[];
}

let uidSeed = 0;

function nextUid(): number {
  uidSeed += 1;
  return uidSeed;
}

export function createCommandDraft(
  command?: TerminalCommand,
): CommandDraft {
  return {
    uid: nextUid(),
    type: command?.type ?? "None",
    fileName: command?.fileName ?? "",
    arguments: command?.arguments ?? "",
    command: command?.command ?? "",
  };
}

export function createEnvDraft(): EnvDraft {
  return { uid: nextUid(), key: "", value: "" };
}

/** 把领域对象转换为可编辑草稿（不修改原对象）。 */
export function toDraft(
  definition: WorkspaceDefinition,
  originalId: string | null = definition.id,
): WorkspaceDraft {
  return {
    originalId,
    id: definition.id,
    name: definition.name,
    description: definition.description ?? "",
    workingDirectory: definition.workingDirectory,
    terminalTitle: definition.terminalTitle,
    shell: definition.shell,
    shellArguments: definition.shellArguments ?? "",
    enabled: definition.enabled,
    order: definition.order,
    tags: definition.tags.join(", "),
    commands: definition.commands.map(createCommandDraft),
    environmentVariables: Object.entries(definition.environmentVariables).map(
      ([key, value]) => ({ uid: nextUid(), key, value }),
    ),
  };
}

/** 与 WPF 版 WorkspaceEditViewModel.WriteBack 一致的写回规则。 */
export function fromDraft(draft: WorkspaceDraft): WorkspaceDefinition {
  const name = draft.name.trim();

  return {
    id: draft.id.trim(),
    name,
    description: draft.description.trim() || undefined,
    workingDirectory: draft.workingDirectory.trim(),
    terminalTitle: draft.terminalTitle.trim() || name,
    shell: draft.shell,
    shellArguments: draft.shellArguments.trim() || undefined,
    commands: draft.commands.map((command) => ({
      type: command.type,
      fileName: command.fileName.trim() || undefined,
      arguments: command.arguments.trim() || undefined,
      command: command.command.trim() || undefined,
    })),
    environmentVariables: dedupeEnvironmentVariables(draft.environmentVariables),
    enabled: draft.enabled,
    order: Number.isFinite(draft.order) ? Math.trunc(draft.order) : 0,
    tags: splitTags(draft.tags),
  };
}

export function splitTags(value: string): string[] {
  const seen = new Set<string>();
  const tags: string[] = [];

  for (const part of value.split(",")) {
    const tag = part.trim();
    if (!tag) {
      continue;
    }

    const key = tag.toLowerCase();
    if (seen.has(key)) {
      continue;
    }

    seen.add(key);
    tags.push(tag);
  }

  return tags;
}

export function dedupeEnvironmentVariables(
  rows: EnvDraft[],
): Record<string, string> {
  const result: Record<string, string> = {};
  const seen = new Set<string>();

  for (const row of rows) {
    const key = row.key.trim();
    if (!key) {
      continue;
    }

    const lower = key.toLowerCase();
    if (seen.has(lower)) {
      continue;
    }

    seen.add(lower);
    result[key] = row.value;
  }

  return result;
}

/** 与 WPF 版「添加」按钮一致：workspace-HHmmss、默认 Shell、order 取最大值 + 1。 */
export function createNewWorkspace(
  config: WorkspaceConfig,
  currentDir: string,
  now: Date = new Date(),
): WorkspaceDefinition {
  const pad = (value: number) => value.toString().padStart(2, "0");
  const stamp = `${pad(now.getHours())}${pad(now.getMinutes())}${pad(now.getSeconds())}`;
  const maxOrder = config.workspaces.reduce(
    (max, workspace) => Math.max(max, workspace.order),
    0,
  );

  return {
    id: `workspace-${stamp}`,
    name: "新工作区",
    terminalTitle: "新工作区",
    workingDirectory: currentDir,
    shell: config.terminal.defaultShell,
    commands: [{ type: "None" }],
    environmentVariables: {},
    enabled: true,
    order: maxOrder + 1,
    tags: [],
  };
}
