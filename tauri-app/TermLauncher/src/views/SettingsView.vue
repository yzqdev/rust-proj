<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { ElMessage, ElMessageBox } from "element-plus";
import {
  open as openDialog,
  save as saveDialog,
} from "@tauri-apps/plugin-dialog";
import { Download, FolderOpen, RefreshCw, Save, Upload } from "lucide-vue-next";
import { useAppStore } from "../stores/app";
import { errorMessage } from "../api";
import { cloneData } from "../lib/clone";
import { LOG_LEVELS, type TerminalAvailability } from "../types";

const app = useAppStore();

const form = ref({
  executable: "wt.exe",
  defaultShell: "pwsh",
  reuseWindow: true,
  keepOpen: true,
  logLevel: "Information",
  showConsole: false,
});

const status = ref("");
const checking = ref(false);
const availability = ref<TerminalAvailability | null>(null);

watch(
  () => app.config,
  (config) => {
    if (!config) return;

    form.value = {
      executable: config.terminal.executable,
      defaultShell: config.terminal.defaultShell,
      reuseWindow: config.terminal.reuseWindow,
      keepOpen: config.terminal.keepOpen,
      logLevel: config.logLevel,
      showConsole: config.showConsole,
    };
  },
  { immediate: true },
);

watch(
  () => app.runtime,
  (runtime) => {
    if (!runtime) return;

    availability.value = {
      isAvailable: runtime.wtAvailable,
      executablePath: runtime.wtPath,
      reason: runtime.wtAvailable
        ? undefined
        : "未找到 wt.exe。可在上方指定完整路径，或安装 Windows Terminal。",
    };
  },
  { immediate: true },
);

onMounted(() => {
  void checkAvailability();
});

async function checkAvailability() {
  checking.value = true;

  try {
    availability.value = await app.checkAvailability(form.value.executable);
  } catch (error) {
    status.value = `检测 wt.exe 失败：${errorMessage(error)}`;
  } finally {
    checking.value = false;
  }
}

async function saveSettings() {
  if (!app.config) {
    return;
  }

  const next = cloneData(app.config);

  next.terminal = {
    executable: form.value.executable.trim(),
    defaultShell: form.value.defaultShell.trim() || "pwsh",
    reuseWindow: form.value.reuseWindow,
    keepOpen: form.value.keepOpen,
  };
  next.logLevel = form.value.logLevel;
  next.showConsole = form.value.showConsole;

  try {
    await app.saveConfig(next);
    status.value = "设置已保存。";
    await app.refreshRuntime();
    await checkAvailability();
    ElMessage.success("设置已保存。");
  } catch (error) {
    status.value = `保存失败：${errorMessage(error)}`;
    ElMessage.error(errorMessage(error));
  }
}

async function openDataDirectory() {
  const dataDir = app.runtime?.dataDir;
  if (!dataDir) return;

  try {
    await app.openDirectory(dataDir);
  } catch (error) {
    ElMessage.error(errorMessage(error));
  }
}

async function exportConfig() {
  try {
    const target = await saveDialog({
      title: "导出配置",
      defaultPath: "termlauncher-config.json",
      filters: [{ name: "JSON", extensions: ["json"] }],
    });

    if (typeof target !== "string") {
      return;
    }

    await app.exportConfig(target);
    ElMessage.success("配置已导出。");
  } catch (error) {
    ElMessage.error(errorMessage(error));
  }
}

async function importConfig() {
  try {
    const source = await openDialog({
      title: "导入配置",
      multiple: false,
      filters: [{ name: "JSON", extensions: ["json"] }],
    });

    if (typeof source !== "string") {
      return;
    }

    await ElMessageBox.confirm(
      "导入将覆盖当前配置（覆盖前会自动备份旧配置），是否继续？",
      "导入配置",
      {
        confirmButtonText: "导入",
        cancelButtonText: "取消",
        type: "warning",
      },
    );

    await app.importConfig(source);
    await checkAvailability();
    ElMessage.success("配置已导入并保存。");
  } catch (error) {
    if (error === "cancel" || error === "close") {
      return;
    }
    ElMessage.error(errorMessage(error));
  }
}
</script>

<template>
  <section class="flex flex-col gap-4">
    <header class="flex flex-wrap items-end justify-between gap-3">
      <div>
        <h1 class="tl-page-title">设置</h1>
        <p class="tl-hint mt-1">Windows Terminal 启动选项、日志级别与配置文件管理。</p>
      </div>
      <el-button type="primary" :icon="Save" @click="saveSettings">
        保存设置
      </el-button>
    </header>

    <div class="grid max-w-[1040px] gap-4 xl:grid-cols-2">
      <el-card shadow="never" class="tl-ep-card">
        <template #header>
          <div>
            <h2 class="tl-section-title">Windows Terminal</h2>
            <p class="tl-hint mt-1">
              启动器只使用参数数组调用 wt.exe，不拼接 Shell 命令字符串。
            </p>
          </div>
        </template>

        <el-form label-position="top" class="tl-settings-form" @submit.prevent>
          <el-form-item label="wt.exe 路径（空或纯文件名时自动定位）">
            <div class="flex w-full gap-2">
              <el-input v-model="form.executable" placeholder="wt.exe" />
              <el-button
                :icon="RefreshCw"
                :loading="checking"
                @click="checkAvailability"
              >
                检测
              </el-button>
            </div>
            <div
              class="mt-1.5 flex items-start gap-1.5 text-[11.5px]"
              :class="availability?.isAvailable ? 'text-ok' : 'text-warn'"
            >
              <el-tag
                :type="availability?.isAvailable ? 'success' : 'warning'"
                size="small"
                effect="light"
              >
                {{ availability?.isAvailable ? "可用" : "未找到" }}
              </el-tag>
              <span class="selectable mt-0.5 break-all text-muted">
                {{
                  availability?.isAvailable
                    ? availability.executablePath
                    : availability?.reason ?? "未检测"
                }}
              </span>
            </div>
          </el-form-item>

          <el-form-item label="默认 Shell（新建工作区未指定时使用）">
            <el-input v-model="form.defaultShell" placeholder="pwsh" />
          </el-form-item>

          <el-form-item label="复用最近窗口（wt -w 0）">
            <div class="flex w-full items-start justify-between gap-4">
              <span class="tl-hint">
                在同一 Windows Terminal 窗口内创建多 Tab。
              </span>
              <el-switch v-model="form.reuseWindow" />
            </div>
          </el-form-item>

          <el-form-item label="命令执行后保持终端打开（-NoExit / /k）">
            <div class="flex w-full items-start justify-between gap-4">
              <span class="tl-hint">
                关闭时使用 -c / /c，命令结束后 Tab 关闭。
              </span>
              <el-switch v-model="form.keepOpen" />
            </div>
          </el-form-item>
        </el-form>
      </el-card>

      <div class="flex flex-col gap-4">
        <el-card shadow="never" class="tl-ep-card">
          <template #header>
            <h2 class="tl-section-title">日志</h2>
          </template>

          <el-form label-position="top" class="tl-settings-form" @submit.prevent>
            <el-form-item label="文件日志级别">
              <el-select v-model="form.logLevel" class="w-full">
                <el-option
                  v-for="level in LOG_LEVELS"
                  :key="level"
                  :label="level"
                  :value="level"
                />
              </el-select>
            </el-form-item>

            <el-form-item label="显示控制台窗口（调试）">
              <div class="flex w-full items-start justify-between gap-4">
                <span class="tl-hint">
                  把与文件日志相同的文本输出到独立控制台窗口；保存设置后立即生效。
                </span>
                <el-switch v-model="form.showConsole" />
              </div>
            </el-form-item>
          </el-form>

          <p class="tl-hint break-all">
            文件日志按天滚动，保留最近 14 天：{{ app.runtime?.logDir }}
          </p>
        </el-card>

        <el-card shadow="never" class="tl-ep-card">
          <template #header>
            <h2 class="tl-section-title">配置与数据</h2>
          </template>

          <div class="tl-label mb-1">配置文件路径</div>
          <el-input :model-value="app.runtime?.configPath" readonly />

          <div class="mt-3 flex flex-wrap gap-2">
            <el-button :icon="FolderOpen" @click="openDataDirectory">
              打开数据目录
            </el-button>
            <el-button :icon="Download" @click="exportConfig">导出配置</el-button>
            <el-button :icon="Upload" @click="importConfig">导入配置</el-button>
          </div>

          <p class="tl-hint mt-3 break-all">
            备份目录：{{ app.runtime?.backupDir }}（保留最近 10 份）
          </p>

          <el-alert
            v-if="app.runtime?.legacyConfigMigrated"
            class="mt-3"
            type="success"
            :closable="false"
            show-icon
            title="已从 WPF 配置迁移（原文件未修改）"
          >
            <span class="selectable break-all">
              {{ app.runtime?.legacyConfigPath }}
            </span>
          </el-alert>
          <p v-else class="tl-hint mt-3 break-all">
            WPF 版配置路径：{{ app.runtime?.legacyConfigPath || "未检测到" }}（仅首次启动时读取，不写入）
          </p>
        </el-card>
      </div>
    </div>

    <div class="flex items-center gap-2 text-[12px] text-muted">
      <span class="truncate">{{ status || app.statusText }}</span>
    </div>
  </section>
</template>
