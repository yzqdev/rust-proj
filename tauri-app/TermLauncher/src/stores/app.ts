import { defineStore } from "pinia";
import { computed, ref } from "vue";
import { api, errorMessage } from "../api";
import { cloneData } from "../lib/clone";
import type {
  LaunchResult,
  RuntimeInfo,
  TerminalAvailability,
  ValidationReport,
  WorkspaceConfig,
  WorkspaceDefinition,
} from "../types";

function sortWorkspaces(items: WorkspaceDefinition[]): WorkspaceDefinition[] {
  return [...items].sort((a, b) => {
    if (a.order !== b.order) {
      return a.order - b.order;
    }
    return a.id.toLowerCase().localeCompare(b.id.toLowerCase());
  });
}

export const useAppStore = defineStore("app", () => {
  const config = ref<WorkspaceConfig | null>(null);
  const runtime = ref<RuntimeInfo | null>(null);
  const validation = ref<Record<string, ValidationReport>>({});
  const loading = ref(true);
  const busy = ref(false);
  const loadError = ref<string | null>(null);
  const statusText = ref("正在加载配置…");
  const selectedIds = ref<string[]>([]);
  const currentId = ref<string | null>(null);

  const workspaces = computed(() =>
    sortWorkspaces(config.value?.workspaces ?? []),
  );
  const enabledCount = computed(
    () => workspaces.value.filter((workspace) => workspace.enabled).length,
  );
  const currentWorkspace = computed(
    () =>
      workspaces.value.find((workspace) => workspace.id === currentId.value) ??
      null,
  );
  const selectedCount = computed(() => selectedIds.value.length);

  async function bootstrap() {
    loading.value = true;
    loadError.value = null;

    try {
      runtime.value = await api.getRuntimeInfo();
      config.value = await api.getConfig();
      await validateAll();
      statusText.value = summaryText();
    } catch (error) {
      loadError.value = errorMessage(error);
      statusText.value = `配置加载失败：${loadError.value}`;
    } finally {
      loading.value = false;
    }
  }

  async function refresh() {
    try {
      config.value = await api.getConfig();
      pruneSelection();
      await validateAll();
      statusText.value = summaryText();
      loadError.value = null;
    } catch (error) {
      loadError.value = errorMessage(error);
      statusText.value = `配置加载失败：${loadError.value}`;
      throw error;
    }
  }

  async function refreshRuntime() {
    runtime.value = await api.getRuntimeInfo();
  }

  async function validateAll() {
    const results = await Promise.all(
      workspaces.value.map(async (workspace) => {
        const report = await api.validateWorkspace(workspace);
        return [workspace.id, report] as const;
      }),
    );

    validation.value = Object.fromEntries(results);
  }

  async function saveConfig(next: WorkspaceConfig) {
    await api.saveConfig(next);
    await refresh();
    statusText.value = "配置已保存。";
  }

  async function saveWorkspace(
    originalId: string | null,
    definition: WorkspaceDefinition,
  ) {
    const current = config.value;
    if (!current) {
      throw new Error("配置尚未加载。");
    }

    const next = cloneData(current);

    if (originalId === null) {
      next.workspaces.push(definition);
    } else {
      const index = next.workspaces.findIndex(
        (workspace) =>
          workspace.id.toLowerCase() === originalId.toLowerCase(),
      );

      if (index < 0) {
        next.workspaces.push(definition);
      } else {
        next.workspaces[index] = definition;
      }
    }

    await saveConfig(next);
    currentId.value = definition.id;
  }

  async function deleteWorkspace(id: string) {
    const current = config.value;
    if (!current) {
      return;
    }

    const next = cloneData(current);
    next.workspaces = next.workspaces.filter(
      (workspace) => workspace.id !== id,
    );

    await saveConfig(next);
    statusText.value = "配置已保存。";
  }

  async function start(ids: string[] | null): Promise<LaunchResult> {
    if (busy.value) {
      throw new Error("已有启动操作正在进行。");
    }

    busy.value = true;
    statusText.value = ids
      ? `启动 ${ids.length} 个工作区…`
      : "启动全部启用的工作区…";

    try {
      const result = ids
        ? await api.startWorkspaces(ids, false)
        : await api.startAllEnabled(false);

      statusText.value = result.success
        ? `已启动 ${result.startedCount} 个工作区。`
        : `启动失败：${result.error ?? "存在未成功的工作区"}`;

      return result;
    } catch (error) {
      statusText.value = `启动异常：${errorMessage(error)}`;
      throw error;
    } finally {
      busy.value = false;
    }
  }

  async function openDirectory(path: string) {
    await api.openDirectory(path);
  }

  async function checkAvailability(
    executable: string,
  ): Promise<TerminalAvailability> {
    return api.checkTerminalAvailability(executable);
  }

  async function importConfig(sourcePath: string) {
    await api.importConfig(sourcePath);
    await refresh();
    await refreshRuntime();
    statusText.value = "配置已导入并保存。";
  }

  async function exportConfig(targetPath: string) {
    await api.exportConfig(targetPath);
    statusText.value = "配置已导出。";
  }

  function setSelection(ids: string[]) {
    selectedIds.value = ids;
  }

  function setCurrent(id: string | null) {
    currentId.value = id;
  }

  function pruneSelection() {
    const available = new Set(workspaces.value.map((workspace) => workspace.id));
    selectedIds.value = selectedIds.value.filter((id) => available.has(id));

    if (currentId.value && !available.has(currentId.value)) {
      currentId.value = null;
    }
  }

  function summaryText(): string {
    return `共 ${workspaces.value.length} 个工作区（启用 ${enabledCount.value}）。`;
  }

  return {
    config,
    runtime,
    validation,
    loading,
    busy,
    loadError,
    statusText,
    selectedIds,
    selectedCount,
    currentId,
    workspaces,
    enabledCount,
    currentWorkspace,
    bootstrap,
    refresh,
    refreshRuntime,
    validateAll,
    saveConfig,
    saveWorkspace,
    deleteWorkspace,
    start,
    openDirectory,
    checkAvailability,
    importConfig,
    exportConfig,
    setSelection,
    setCurrent,
  };
});
