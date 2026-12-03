<script setup lang="ts">
import { ref } from "vue";
import { ElMessage, ElMessageBox } from "element-plus";
import {
  CheckSquare,
  FolderOpen,
  MoreHorizontal,
  Pencil,
  Play,
  Plus,
  RefreshCw,
  Trash2,
} from "lucide-vue-next";
import { useAppStore } from "../stores/app";
import { errorMessage } from "../api";
import {
  describeValidation,
  displayCommand,
  type StatusTone,
} from "../lib/display";
import { createNewWorkspace } from "../lib/workspaceDraft";
import { cloneData } from "../lib/clone";
import WorkspaceEditDialog from "../components/WorkspaceEditDialog.vue";
import LaunchResultDialog from "../components/LaunchResultDialog.vue";
import type { LaunchResult, WorkspaceDefinition } from "../types";

const app = useAppStore();

const editorVisible = ref(false);
const editorTarget = ref<WorkspaceDefinition | null>(null);
const editorIsNew = ref(false);

const resultVisible = ref(false);
const launchResult = ref<LaunchResult | null>(null);

function statusOf(id: string) {
  return describeValidation(app.validation[id]);
}

function statusTagType(tone: StatusTone): "success" | "warning" | "danger" | "info" {
  switch (tone) {
    case "ok":
      return "success";
    case "warn":
      return "warning";
    case "error":
      return "danger";
    default:
      return "info";
  }
}

function onSelectionChange(rows: WorkspaceDefinition[]) {
  app.setSelection(rows.map((row) => row.id));
}

function onCurrentChange(row: WorkspaceDefinition | null) {
  app.setCurrent(row?.id ?? null);
}

async function refresh() {
  try {
    await app.refresh();
    ElMessage.success("配置已刷新。");
  } catch (error) {
    ElMessage.error(errorMessage(error));
  }
}

function addWorkspace() {
  if (!app.config) {
    return;
  }

  editorTarget.value = createNewWorkspace(
    app.config,
    app.runtime?.currentDir ?? "",
  );
  editorIsNew.value = true;
  editorVisible.value = true;
}

function editWorkspace(target: WorkspaceDefinition | null) {
  if (!target) {
    return;
  }

  editorTarget.value = cloneData(target);
  editorIsNew.value = false;
  editorVisible.value = true;
}

async function openDirectory(target: WorkspaceDefinition | null) {
  if (!target) {
    return;
  }

  try {
    await app.openDirectory(target.workingDirectory);
  } catch (error) {
    ElMessage.error(errorMessage(error));
  }
}

async function deleteWorkspace(target: WorkspaceDefinition | null) {
  if (!target) {
    return;
  }

  try {
    await ElMessageBox.confirm(
      `确认删除工作区 ${target.id}（${target.name}）？`,
      "删除工作区",
      {
        confirmButtonText: "删除",
        cancelButtonText: "取消",
        type: "warning",
        confirmButtonClass: "el-button--danger",
      },
    );
  } catch {
    return;
  }

  try {
    await app.deleteWorkspace(target.id);
    ElMessage.success("工作区已删除。");
  } catch (error) {
    ElMessage.error(errorMessage(error));
  }
}

async function runStart(ids: string[] | null) {
  try {
    const result = await app.start(ids);

    if (
      !result.success ||
      result.entries.some((entry) => !entry.success)
    ) {
      launchResult.value = result;
      resultVisible.value = true;
      return;
    }

    ElMessage.success(`已启动 ${result.startedCount} 个工作区。`);
  } catch (error) {
    ElMessage.error(errorMessage(error));
  }
}

function startAll() {
  void runStart(null);
}

function startSelected() {
  if (app.selectedCount === 0) {
    ElMessage.warning("请先勾选要启动的工作区。");
    return;
  }

  void runStart([...app.selectedIds]);
}

function startOne(target: WorkspaceDefinition) {
  void runStart([target.id]);
}

function onRowCommand(command: string, row: WorkspaceDefinition) {
  if (command === "edit") {
    editWorkspace(row);
  } else if (command === "open") {
    void openDirectory(row);
  } else if (command === "delete") {
    void deleteWorkspace(row);
  }
}
</script>

<template>
  <section class="tl-workspace-view flex min-h-0 flex-1 flex-col gap-4">
    <header class="flex flex-wrap items-end justify-between gap-3">
      <div class="min-w-0">
        <h1 class="tl-page-title">工作区</h1>
        <p class="tl-hint mt-1">
          一次启动 Windows Terminal 多 Tab；每个 Tab 拥有独立的标题、工作目录与初始化命令。
        </p>
      </div>

      <div class="tl-toolbar flex flex-wrap items-center gap-2">
        <el-button
          type="primary"
          class="tl-btn-primary"
          :icon="Play"
          :loading="app.busy"
          @click="startAll"
        >
          启动全部
        </el-button>
        <el-button
          class="tl-btn-secondary"
          :icon="CheckSquare"
          :disabled="app.busy || app.selectedCount === 0"
          @click="startSelected"
        >
          启动选中{{ app.selectedCount ? `（${app.selectedCount}）` : "" }}
        </el-button>

        <span class="tl-toolbar-divider" aria-hidden="true" />

        <el-button class="tl-btn-secondary" :icon="Plus" @click="addWorkspace">
          添加
        </el-button>
        <el-button
          class="tl-btn-secondary"
          :icon="Pencil"
          :disabled="!app.currentWorkspace"
          @click="editWorkspace(app.currentWorkspace)"
        >
          编辑
        </el-button>
        <el-button
          class="tl-btn-secondary"
          :icon="FolderOpen"
          :disabled="!app.currentWorkspace"
          @click="openDirectory(app.currentWorkspace)"
        >
          打开目录
        </el-button>
        <el-button
          type="danger"
          plain
          class="tl-btn-danger"
          :icon="Trash2"
          :disabled="!app.currentWorkspace"
          @click="deleteWorkspace(app.currentWorkspace)"
        >
          删除
        </el-button>

        <span class="tl-toolbar-divider" aria-hidden="true" />

        <el-tooltip content="刷新配置" placement="bottom">
          <el-button
            circle
            class="tl-btn-icon"
            :icon="RefreshCw"
            :disabled="app.busy"
            aria-label="刷新配置"
            @click="refresh"
          />
        </el-tooltip>
      </div>
    </header>

    <el-card
      v-loading="app.loading || app.busy"
      shadow="never"
      class="tl-ep-card tl-table-card flex min-h-0 flex-1 flex-col overflow-hidden"
      :body-style="{ padding: '0' }"
    >
      <el-table
        :data="app.workspaces"
        row-key="id"
        class="tl-table"
        height="100%"
        highlight-current-row
        @selection-change="onSelectionChange"
        @current-change="onCurrentChange"
        @row-dblclick="editWorkspace"
      >
        <el-table-column type="selection" width="44" />

        <el-table-column label="名称" prop="name" min-width="110" show-overflow-tooltip>
          <template #default="{ row }">
            <span class="font-medium">{{ row.name }}</span>
          </template>
        </el-table-column>

        <el-table-column label="Id" prop="id" width="120" show-overflow-tooltip>
          <template #default="{ row }">
            <span class="font-mono text-[11.5px] text-muted">{{ row.id }}</span>
          </template>
        </el-table-column>

        <el-table-column label="描述" min-width="140" show-overflow-tooltip>
          <template #default="{ row }">
            <span :class="{ 'text-muted': !row.description }">
              {{ row.description || "—" }}
            </span>
          </template>
        </el-table-column>

        <el-table-column label="工作目录" min-width="240" show-overflow-tooltip>
          <template #default="{ row }">
            <span class="selectable font-mono text-[11.5px]">{{ row.workingDirectory }}</span>
          </template>
        </el-table-column>

        <el-table-column label="命令" min-width="220" show-overflow-tooltip>
          <template #default="{ row }">
            <span class="font-mono text-[11.5px] text-muted">
              {{ displayCommand(row.commands) }}
            </span>
          </template>
        </el-table-column>

        <el-table-column label="启用" width="84" align="center">
          <template #default="{ row }">
            <el-tag
              :type="row.enabled ? 'success' : 'info'"
              size="small"
              effect="light"
            >
              {{ row.enabled ? "启用" : "停用" }}
            </el-tag>
          </template>
        </el-table-column>

        <el-table-column label="状态" width="120" show-overflow-tooltip>
          <template #default="{ row }">
            <el-tag
              :type="statusTagType(statusOf(row.id).tone)"
              size="small"
              effect="light"
            >
              {{ statusOf(row.id).text }}
            </el-tag>
          </template>
        </el-table-column>

        <el-table-column label="操作" width="132" fixed="right" align="center">
          <template #default="{ row }">
            <div class="flex items-center justify-center gap-1">
              <el-button
                link
                type="primary"
                size="small"
                class="tl-row-action"
                @click.stop="startOne(row)"
              >
                启动
              </el-button>
              <el-dropdown trigger="click" @command="(cmd: string) => onRowCommand(cmd, row)">
                <el-button
                  link
                  size="small"
                  class="tl-row-action"
                  aria-label="更多操作"
                >
                  <el-icon><MoreHorizontal :size="16" /></el-icon>
                </el-button>
                <template #dropdown>
                  <el-dropdown-menu>
                    <el-dropdown-item command="edit">
                      <el-icon><Pencil /></el-icon>编辑
                    </el-dropdown-item>
                    <el-dropdown-item command="open">
                      <el-icon><FolderOpen /></el-icon>打开目录
                    </el-dropdown-item>
                    <el-dropdown-item command="delete" divided>
                      <el-icon><Trash2 /></el-icon>
                      <span class="text-danger">删除</span>
                    </el-dropdown-item>
                  </el-dropdown-menu>
                </template>
              </el-dropdown>
            </div>
          </template>
        </el-table-column>

        <template #empty>
          <el-empty
            :image-size="64"
            description="暂无工作区，点击「添加」创建。"
          />
        </template>
      </el-table>
    </el-card>
  </section>

  <WorkspaceEditDialog
    v-model="editorVisible"
    :workspace="editorTarget"
    :is-new="editorIsNew"
  />

  <LaunchResultDialog v-model="resultVisible" :result="launchResult" />
</template>
