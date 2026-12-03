<script setup lang="ts">
import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { Moon, Sunny, Monitor, EditPen, Calendar, Coin, Setting, Files } from '@element-plus/icons-vue'
import { useAppStore } from '../stores/appStore'

const route = useRoute()
const router = useRouter()
const appStore = useAppStore()

const NAV_ITEMS = [
  { path: '/', label: '工作台', icon: Monitor },
  { path: '/library', label: '知识库', icon: Files },
  { path: '/tasks', label: '任务', icon: EditPen },
  { path: '/resources', label: '资源', icon: Coin },
  { path: '/calendar', label: '日历', icon: Calendar },
  { path: '/settings', label: '设置', icon: Setting }
]

const activePath = computed(() => route.path)
const version = computed(() => appStore.versions?.app ?? '')

function cycleTheme(): void {
  const order = ['light', 'dark', 'system'] as const
  const current = appStore.settings?.theme ?? 'system'
  const next = order[(order.indexOf(current) + 1) % order.length]!
  void appStore.setTheme(next)
}

const themeIcon = computed(() => {
  const theme = appStore.settings?.theme ?? 'system'
  return theme === 'dark' ? Moon : theme === 'light' ? Sunny : Monitor
})
</script>

<template>
  <aside class="flex flex-col w-[212px] flex-shrink-0 border-r bg-[var(--ink-bg-sidebar,#eef0f4)] dark:bg-[#17181d]" :style="{ backgroundColor: 'var(--ink-bg)' }">
    <!-- 品牌 -->
    <div class="flex items-center gap-2.5 px-4 pt-4 pb-5">
      <div class="w-8 h-8 rounded-lg flex items-center justify-center text-white font-bold" style="background: var(--ink-accent)">
        墨
      </div>
      <div class="leading-tight">
        <div class="font-bold text-[15px]">InkNote</div>
        <div class="text-[11px] ink-text-3">个人知识工作空间</div>
      </div>
    </div>

    <!-- 导航(Router 驱动选中态) -->
    <nav class="flex flex-col gap-1 px-2">
      <button
        v-for="item in NAV_ITEMS"
        :key="item.path"
        class="flex items-center gap-2.5 px-3 py-2 rounded-lg text-[13.5px] font-medium transition-colors cursor-pointer border-none"
        :class="activePath === item.path ? 'nav-active' : 'nav-idle'"
        @click="router.push(item.path)"
      >
        <el-icon :size="16"><component :is="item.icon" /></el-icon>
        {{ item.label }}
      </button>
    </nav>

    <div class="mt-auto px-3 pb-4 pt-3 border-t" :style="{ borderColor: 'var(--ink-border)' }">
      <div class="flex items-center justify-between px-1">
        <span class="font-mono text-[11px] ink-text-3">v{{ version }}</span>
        <button
          class="border-none cursor-pointer p-1.5 rounded-md transition-colors"
          :title="`主题:${appStore.settings?.theme ?? 'system'}(点击切换)`"
          @click="cycleTheme"
        >
          <el-icon :size="15"><component :is="themeIcon" /></el-icon>
        </button>
      </div>
    </div>
  </aside>
</template>

<style scoped>
aside {
  border-color: var(--ink-border);
}

.nav-idle {
  background: transparent;
  color: var(--ink-text-2);
}

.nav-idle:hover {
  background: var(--el-fill-color-light);
  color: var(--ink-text-1);
}

.nav-active {
  background: color-mix(in srgb, var(--ink-accent) 12%, transparent);
  color: var(--ink-accent);
}
</style>
