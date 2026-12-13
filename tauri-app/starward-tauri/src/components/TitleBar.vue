<script setup lang="ts">
import { getCurrentWindow } from '@tauri-apps/api/window'

async function minimize() {
  await getCurrentWindow().minimize()
}

async function toggleMaximize() {
  const window = getCurrentWindow()
  if (await window.isMaximized()) await window.unmaximize()
  else await window.maximize()
}

async function close() {
  await getCurrentWindow().close()
}
</script>

<template>
  <div class="titlebar">
    <div class="titlebar-drag" data-tauri-drag-region @mousedown="() => {}"></div>
    <button class="window-button" title="最小化" @click="minimize">−</button>
    <button class="window-button" title="最大化" @click="toggleMaximize">□</button>
    <button class="window-button close" title="关闭" @click="close">×</button>
  </div>
</template>
