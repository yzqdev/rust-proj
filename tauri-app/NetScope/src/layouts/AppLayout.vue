<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { Radar, Monitor, ScanLine, Network, History, Star, Settings, Sun, Moon, CircleHelp, Wifi, RefreshCw, Check, TriangleAlert, CircleX, Info } from 'lucide-vue-next';
import { useAppStore } from '@/stores/app';
import { useScanStore } from '@/stores/scan';

const route = useRoute();
const router = useRouter();
const app = useAppStore();
const scan = useScanStore();
const collapsed = ref(false);

const navItems = [
  { path: '/workbench', title: '扫描工作台', icon: Radar },
  { path: '/devices', title: '设备管理', icon: Monitor },
  { path: '/ports', title: '端口扫描', icon: ScanLine },
  { path: '/interfaces', title: '网络接口', icon: Network },
  { path: '/history', title: '扫描历史', icon: History },
  { path: '/favorites', title: '收藏设备', icon: Star },
];

const currentTitle = computed(() =>
  [...navItems, { path: '/settings', title: '应用设置' }]
    .find((n) => n.path === route.path)?.title ?? 'NetScope',
);

const statusText = computed(() => {
  switch (scan.state) {
    case 'running': return '扫描中';
    case 'paused': return '已暂停';
    case 'completed': return '扫描完成';
    case 'cancelled': return '已取消';
    case 'failed': return '扫描失败';
    default: return '就绪';
  }
});

function toggleTheme() {
  const next = app.settings.theme === 'dark' ? 'light'
    : app.settings.theme === 'light' ? 'system' : 'dark';
  void app.updateSettings({ theme: next });
}

onMounted(() => {
  const onKey = (e: KeyboardEvent) => {
    if (!(e.ctrlKey || e.metaKey)) return;
    if (e.key === '1') { e.preventDefault(); void router.push('/workbench'); }
    if (e.key === '2') { e.preventDefault(); void router.push('/ports'); }
    if (e.key === ',') { e.preventDefault(); void router.push('/settings'); }
  };
  window.addEventListener('keydown', onKey);
});
</script>

<template>
  <div class="flex h-screen w-screen flex-col overflow-hidden bg-[var(--ns-bg)] text-[var(--ns-text)]">
    <!-- 顶栏 -->
    <header class="flex h-12 shrink-0 items-center justify-between border-b border-[var(--ns-border)] bg-[var(--ns-surface)] px-4">
      <div class="flex items-center gap-3">
        <div class="flex h-7 w-7 items-center justify-center rounded bg-[var(--ns-primary)] text-white">
          <el-icon :size="16"><Radar /></el-icon>
        </div>
        <div class="flex items-baseline gap-2">
          <span class="text-[15px] font-semibold tracking-tight">NetScope</span>
          <span class="text-[11px] ns-muted">{{ currentTitle }}</span>
        </div>
      </div>
      <div class="flex items-center gap-4 text-xs ns-muted">
        <div class="flex items-center gap-1" :title="app.activeInterface?.description ?? '未选择接口'">
          <el-icon><Wifi /></el-icon>
          <span class="max-w-44 truncate">{{ app.activeInterface?.ipv4?.[0] ?? '无可用接口' }}</span>
        </div>
        <div class="flex items-center gap-1">
          <span class="ns-status-dot" :class="{
            'ns-dot-running': scan.state === 'running',
            'ns-dot-paused': scan.state === 'paused',
            'ns-dot-up': scan.state === 'completed',
            'ns-dot-unknown': !scan.state,
            'ns-dot-down': scan.state === 'cancelled' || scan.state === 'failed',
          }" />
          <span>{{ statusText }}</span>
        </div>
        <el-tooltip content="切换主题" placement="bottom">
          <button class="rounded p-1.5 hover:bg-[var(--ns-surface-muted)]" :aria-label="`切换主题，当前 ${app.settings.theme}`" @click="toggleTheme">
            <el-icon :size="16"><Sun v-if="app.settings.theme === 'light'" /><Moon v-else /></el-icon>
          </button>
        </el-tooltip>
        <el-tooltip content="快捷键：Ctrl+1 工作台 / Ctrl+2 端口 / Ctrl+, 设置" placement="bottom">
          <el-icon class="cursor-help"><CircleHelp /></el-icon>
        </el-tooltip>
      </div>
    </header>

    <div class="flex min-h-0 flex-1">
      <!-- 侧边栏 -->
      <aside class="flex shrink-0 flex-col border-r border-[var(--ns-border)] bg-[var(--ns-surface)] transition-all duration-150"
        :class="collapsed ? 'w-14' : 'w-52'">
        <nav class="flex-1 space-y-0.5 p-2">
          <RouterLink v-for="item in navItems" :key="item.path" :to="item.path"
            class="flex h-9 items-center gap-2.5 rounded px-2.5 text-[13px] transition-colors"
            :class="route.path === item.path
              ? 'bg-[var(--ns-primary)]/10 font-medium text-[var(--ns-primary)]'
              : 'hover:bg-[var(--ns-surface-muted)]'"
            :title="collapsed ? item.title : undefined">
            <el-icon :size="17" class="shrink-0"><component :is="item.icon" /></el-icon>
            <span v-if="!collapsed">{{ item.title }}</span>
          </RouterLink>
        </nav>
        <div class="space-y-0.5 border-t border-[var(--ns-border)] p-2">
          <RouterLink to="/settings"
            class="flex h-9 items-center gap-2.5 rounded px-2.5 text-[13px] hover:bg-[var(--ns-surface-muted)]"
            :class="route.path === '/settings' ? 'bg-[var(--ns-primary)]/10 text-[var(--ns-primary)]' : ''">
            <el-icon :size="17"><Settings /></el-icon>
            <span v-if="!collapsed">设置</span>
          </RouterLink>
          <button class="flex h-9 w-full items-center gap-2.5 rounded px-2.5 text-[13px] hover:bg-[var(--ns-surface-muted)]"
            @click="collapsed = !collapsed">
            <el-icon :size="17"><RefreshCw /></el-icon>
            <span v-if="!collapsed">收起侧栏</span>
          </button>
        </div>
      </aside>

      <!-- 主内容 -->
      <main class="min-w-0 flex-1 overflow-auto p-4">
        <slot />
      </main>
    </div>

    <!-- Toast -->
    <div class="pointer-events-none fixed bottom-4 right-4 z-[3000] flex w-80 flex-col gap-2">
      <TransitionGroup name="fade">
        <div v-for="t in app.toasts" :key="t.id"
          class="pointer-events-auto flex items-start gap-2 rounded-md border border-[var(--ns-border)] bg-[var(--ns-surface)] px-3 py-2.5 shadow-lg"
          role="status">
          <el-icon :size="15" class="mt-0.5" :class="{
            'text-[var(--ns-success)]': t.type === 'success',
            'text-[var(--ns-warning)]': t.type === 'warning',
            'text-[var(--ns-danger)]': t.type === 'error',
            'text-[var(--ns-primary)]': t.type === 'info',
          }">
            <CircleX v-if="t.type === 'error'" />
            <TriangleAlert v-else-if="t.type === 'warning'" />
            <Check v-else-if="t.type === 'success'" />
            <Info v-else />
          </el-icon>
          <span class="flex-1 text-xs leading-relaxed">{{ t.message }}</span>
          <button class="text-[var(--ns-text-muted)] hover:text-[var(--ns-text)]" @click="app.dismiss(t.id)">×</button>
        </div>
      </TransitionGroup>
    </div>

    <div v-if="app.loading" class="fixed inset-0 z-[4000] flex items-center justify-center bg-black/20">
      <el-card class="w-64 text-center"><el-icon class="is-loading"><RefreshCw /></el-icon><div class="mt-2">正在加载 NetScope…</div></el-card>
    </div>
  </div>
</template>
