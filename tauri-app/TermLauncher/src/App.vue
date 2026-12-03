<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import {
  LayoutGrid,
  Loader2,
  Moon,
  ScrollText,
  Settings as SettingsIcon,
  Sun,
  Terminal,
} from "lucide-vue-next";
import WorkspaceListView from "./views/WorkspaceListView.vue";
import SettingsView from "./views/SettingsView.vue";
import LogsView from "./views/LogsView.vue";
import { useAppStore } from "./stores/app";
import { useLogStore } from "./stores/logs";
import { useTheme } from "./composables/useTheme";
import type { ViewKey } from "./types-ui";

const app = useAppStore();
const logs = useLogStore();
const { mode, toggle } = useTheme();

const active = ref<ViewKey>("workspaces");
const migrationDismissed = ref(false);
const migrationErrorDismissed = ref(false);

const navItems = [
  { key: "workspaces" as const, label: "工作区", icon: LayoutGrid },
  { key: "settings" as const, label: "设置", icon: SettingsIcon },
  { key: "logs" as const, label: "日志", icon: ScrollText },
];

const version = computed(() => app.runtime?.version ?? "1.0.0");

function handleSelect(index: string) {
  active.value = index as ViewKey;
}

onMounted(async () => {
  try {
    await logs.init();
  } catch {
    // 日志事件不可用时不影响主流程。
  }

  await app.bootstrap();
});
</script>

<template>
  <div class="flex h-screen select-none overflow-hidden bg-canvas text-ink">
    <aside class="flex w-[232px] shrink-0 flex-col border-r border-line bg-surface">
      <div class="flex items-center gap-3 px-4 pb-5 pt-5">
        <div
          class="flex h-9 w-9 items-center justify-center rounded-[10px] bg-accent text-white shadow-sm"
        >
          <Terminal :size="19" :stroke-width="2.1" />
        </div>
        <div class="min-w-0">
          <div class="text-[14px] font-semibold leading-tight">TermLauncher</div>
          <div class="tl-hint mt-0.5 truncate">Windows 工作区启动器</div>
        </div>
      </div>

      <el-menu
        :default-active="active"
        class="tl-nav-menu px-2.5"
        @select="handleSelect"
      >
        <el-menu-item
          v-for="item in navItems"
          :key="item.key"
          :index="item.key"
        >
          <el-icon><component :is="item.icon" /></el-icon>
          <span>{{ item.label }}</span>
        </el-menu-item>
      </el-menu>

      <div class="flex-1" />

      <div class="space-y-2 border-t border-line px-3 py-3">
        <el-button
          text
          class="tl-theme-button"
          :icon="mode === 'dark' ? Sun : Moon"
          @click="toggle"
        >
          {{ mode === "dark" ? "浅色主题" : "深色主题" }}
        </el-button>
        <div class="flex items-center justify-between px-3 text-[11px] text-muted">
          <span>v{{ version }}</span>
          <span>Windows Terminal</span>
        </div>
      </div>
    </aside>

    <main class="flex min-w-0 flex-1 flex-col">
      <div class="flex min-h-0 flex-1 flex-col overflow-hidden">
        <div class="flex min-h-0 flex-1 flex-col gap-4 p-6">
          <el-alert
            v-if="app.loadError"
            type="error"
            :closable="false"
            show-icon
            title="配置加载失败"
          >
            <div class="flex items-start justify-between gap-3">
              <span class="selectable break-all">{{ app.loadError }}</span>
              <el-button size="small" @click="app.bootstrap()">重试</el-button>
            </div>
          </el-alert>

          <el-alert
            v-if="app.runtime?.legacyConfigMigrated && !migrationDismissed"
            type="success"
            show-icon
            title="已从 WPF 版配置迁移"
            @close="migrationDismissed = true"
          >
            <span class="selectable break-all">
              原配置 {{ app.runtime?.legacyConfigPath }} 已复制到独立数据目录，原文件未被修改。
            </span>
          </el-alert>

          <el-alert
            v-if="app.runtime?.legacyMigrationError && !migrationErrorDismissed"
            type="warning"
            show-icon
            title="旧配置迁移失败，已使用默认配置"
            @close="migrationErrorDismissed = true"
          >
            <span class="selectable break-all">
              {{ app.runtime?.legacyMigrationError }}
            </span>
          </el-alert>

          <Transition name="tl-fade" mode="out-in">
            <WorkspaceListView v-if="active === 'workspaces'" key="workspaces" />
            <SettingsView v-else-if="active === 'settings'" key="settings" />
            <LogsView v-else key="logs" />
          </Transition>
        </div>
      </div>

      <footer
        class="flex h-9 shrink-0 items-center gap-2 border-t border-line bg-surface px-4 text-[11.5px] text-muted"
      >
        <Loader2 v-if="app.busy" :size="13" class="animate-spin text-accent" />
        <span class="truncate">{{ app.statusText }}</span>
        <span class="flex-1" />
        <span class="flex items-center gap-1.5">
          <span
            class="h-1.5 w-1.5 rounded-full"
            :class="app.runtime?.wtAvailable ? 'bg-ok' : 'bg-warn'"
          />
          {{ app.runtime?.wtAvailable ? "wt.exe 已就绪" : "未找到 wt.exe" }}
        </span>
      </footer>
    </main>
  </div>
</template>
