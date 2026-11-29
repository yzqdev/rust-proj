<script setup lang="ts">
import { ref } from 'vue'
import { useRoute } from 'vue-router'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { invoke } from '../../services/api'
import { useAppStore } from '../../stores/app'
import { useGachaStore } from '../../stores/gacha'

const appStore = useAppStore()
const gachaStore = useGachaStore()
const route = useRoute()
const maximized = ref(false)

const appWindow = getCurrentWindow()

async function toggleMaximize(): Promise<void> {
  maximized.value = await invoke('window:toggleMaximize')
}

/**
 * 标题栏按下 → 显式调用 startDragging 进入系统模态拖拽循环（Tauri 官方机制，
 * 权限 core:window:allow-start-dragging，经 capabilities 授予）。
 * 注意：不要把拖拽触发放到 mousemove 监听里——拖动时指针会立刻离开标题栏，
 * mousemove 不会冒泡回本 div，startDragging 永远不会触发。
 * 双击切换最大化（与原生标题栏一致）；按钮区域不参与拖拽。
 */
function onTitlebarMouseDown(e: MouseEvent): void {
  if (e.button !== 0) return
  const el = e.target as HTMLElement | null
  if (el?.closest('button')) return
  if (e.detail === 2) {
    void toggleMaximize()
    return
  }
  void appWindow.startDragging()
}

const title = () => String(route.meta['title'] ?? 'GachaTool')
</script>

<template>
  <div
    class="titlebar no-select flex h-10 items-center border-b border-[var(--app-border)] bg-[var(--app-surface)] px-4"
    @mousedown="onTitlebarMouseDown"
  >
    <div class="flex items-center gap-2 text-sm font-semibold">
      <span class="brand-mark h-5 w-5 rounded-md text-[10px]">GW</span>
      <span>GachaTool</span>
      <span class="text-[var(--app-muted)]">/ {{ title() }}</span>
    </div>
    <div class="ml-auto flex items-center gap-4 text-xs text-[var(--app-muted)]">
      <span v-if="gachaStore.currentUid" class="flex items-center gap-1">
        <span class="status-dot" />
        UID {{ gachaStore.currentUid }}
      </span>
      <span v-if="appStore.appInfo">v{{ appStore.appInfo.version }}</span>
    </div>
    <div class="ml-4 flex h-full items-center">
      <button class="titlebar-btn" title="最小化" @click="invoke('window:minimize')">─</button>
      <button class="titlebar-btn" :title="maximized ? '还原' : '最大化'" @click="toggleMaximize">{{ maximized ? '❐' : '□' }}</button>
      <button class="titlebar-btn titlebar-btn--close" title="关闭" @click="invoke('window:close')">×</button>
    </div>
  </div>
</template>

<style scoped>
.titlebar { cursor: default; }
.titlebar-btn {
  width: 40px; height: 100%; display: flex; align-items: center; justify-content: center;
  color: var(--app-muted); font-size: 15px;
  transition: background 0.15s ease, color 0.15s ease;
}
.titlebar-btn:hover { background: var(--app-surface-2); color: var(--app-text); }
.titlebar-btn--close:hover { background: var(--color-danger); color: #fff; }
.status-dot {
  width: 6px; height: 6px; border-radius: 50%;
  background: var(--color-success); display: inline-block;
}
</style>
