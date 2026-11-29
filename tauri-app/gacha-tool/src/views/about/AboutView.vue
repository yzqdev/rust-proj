<script setup lang="ts">
import { invoke } from '../../services/api'
import { useAppStore } from '../../stores/app'

const appStore = useAppStore()

const links = [
  { label: 'GitHub 仓库', url: 'https://github.com/yuanhaodong/WaveTools' },
  { label: '问题反馈', url: 'https://github.com/yuanhaodong/WaveTools/issues' },
  { label: '贡献代码', url: 'https://github.com/yuanhaodong/WaveTools' },
]
</script>

<template>
  <div class="mx-auto max-w-[720px] space-y-5">
    <div class="app-card flex items-center gap-5 p-8">
      <div class="brand-mark h-16 w-16 rounded-2xl text-2xl">GW</div>
      <div>
        <h1 class="text-2xl font-bold">GachaTool</h1>
        <p class="mt-1 text-sm text-[var(--app-muted)]">鸣潮抽卡记录管理与统计分析工具</p>
        <p class="mt-2 text-xs text-[var(--app-muted)]">Copyright © 2026 GachaTool Contributors</p>
      </div>
    </div>

    <div class="app-card p-6">
      <h2 class="mb-4 text-base font-semibold">版本信息</h2>
      <div class="grid grid-cols-2 gap-y-3 text-sm">
        <div>应用版本：<b>{{ appStore.appInfo?.version ?? '—' }}</b></div>
        <div>Electron：<b>{{ appStore.appInfo?.electronVersion ?? '—' }}</b></div>
        <div>Chromium：<b>{{ appStore.appInfo?.chromiumVersion ?? '—' }}</b></div>
        <div>Node.js：<b>{{ appStore.appInfo?.nodeVersion ?? '—' }}</b></div>
        <div>运行模式：<b>{{ appStore.appInfo?.isDev ? '开发' : '生产' }}</b></div>
        <div>数据目录：<b class="break-all">{{ appStore.appInfo?.dataPath ?? '—' }}</b></div>
      </div>
    </div>

    <div class="app-card p-6">
      <h2 class="mb-4 text-base font-semibold">相关链接</h2>
      <div class="space-y-2">
        <button v-for="link in links" :key="link.url + link.label" class="flex w-full items-center justify-between rounded-lg px-3 py-2 text-left text-sm hover:bg-[var(--app-bg)]" @click="invoke('app:openExternal', { url: link.url })">
          <span>{{ link.label }}</span><span class="text-[var(--app-muted)]">↗</span>
        </button>
      </div>
    </div>
  </div>
</template>
