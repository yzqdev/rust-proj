<script setup lang="ts">
import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import {
  House, Ticket, List, Coin, Document, InfoFilled,
  Setting, Sunny, Moon, FolderOpened, Star, DataLine, Calendar,
} from '@element-plus/icons-vue'
import { useAppStore } from '../../stores/app'
import { useGachaStore } from '../../stores/gacha'

const route = useRoute()
const router = useRouter()
const appStore = useAppStore()
const gachaStore = useGachaStore()

// 保留全部现有入口，仅做语义分组与视觉统一；不新增/删除路由
const primaryItems = [
  { path: '/home', icon: House, label: '数据总览' },
  { path: '/gacha', icon: Ticket, label: '抽卡记录' },
  { path: '/yihuan', icon: Star, label: '异环抽卡' },
  { path: '/yihuan/records', icon: DataLine, label: '异环记录' },
  { path: '/records', icon: List, label: '记录管理' },
  { path: '/database', icon: Coin, label: '数据查询' },
  { path: '/sign', icon: Calendar, label: '每日签到' },
]
const secondaryItems = [
  { path: '/logs', icon: Document, label: '运行日志' },
  { path: '/about', icon: InfoFilled, label: '关于' },
]

const isDark = computed(() => appStore.config?.Config_DayNight === '2')
const versionText = computed(() =>
  appStore.appInfo ? `v${appStore.appInfo.version}` : 'GachaTool')

/** 显式路由跳转，不依赖 el-menu 的 router 集成（多实例时点击/高亮会不同步） */
function go(path: string): void {
  if (route.path !== path) void router.push(path)
}

function toggleTheme(): void {
  void appStore.setTheme(isDark.value ? 1 : 2)
}
</script>

<template>
  <aside class="side-nav flex w-[212px] shrink-0 flex-col border-r border-[var(--app-border)]" style="background: var(--app-sidebar)">
    <!-- 品牌区 -->
    <div class="flex items-center gap-2.5 px-4 py-4">
      <div class="brand-mark h-9 w-9 rounded-[10px] text-[15px] tracking-tight">GW</div>
      <div class="min-w-0">
        <div class="text-[13px] font-semibold leading-tight text-[var(--app-text)]">GachaTool</div>
        <div class="mt-0.5 text-[10px] leading-tight text-[var(--app-muted)]">鸣潮抽卡数据分析</div>
      </div>
    </div>

    <!-- 主导航 -->
    <nav class="flex-1 overflow-auto px-3">
      <div class="nav-group-label">分析工作台</div>
      <button
        v-for="item in primaryItems"
        :key="item.path"
        class="nav-item"
        :class="{ 'is-active': route.path === item.path }"
        @click="go(item.path)"
      >
        <el-icon><component :is="item.icon" /></el-icon>
        <span>{{ item.label }}</span>
      </button>

      <div class="nav-group-label mt-4">其他</div>
      <button
        v-for="item in secondaryItems"
        :key="item.path"
        class="nav-item"
        :class="{ 'is-active': route.path === item.path }"
        @click="go(item.path)"
      >
        <el-icon><component :is="item.icon" /></el-icon>
        <span>{{ item.label }}</span>
      </button>
    </nav>

    <!-- 底部状态区 -->
    <div class="border-t border-[var(--app-border)] px-3 py-3">
      <div class="status-block">
        <div class="status-row">
          <span class="status-dot" :class="gachaStore.uids.length ? 'online' : 'idle'" />
          <span class="truncate">{{ gachaStore.uids.length ? `数据源 · ${gachaStore.uids.length} 个 UID` : '数据源 · 未加载' }}</span>
        </div>
        <div class="status-row">
          <el-icon><FolderOpened /></el-icon>
          <span class="truncate" :title="appStore.config?.Config_GamePath">
            {{ appStore.config?.Config_GamePath && appStore.config.Config_GamePath !== 'Null' ? '游戏路径已配置' : '游戏路径未配置' }}
          </span>
        </div>
      </div>

      <div class="mt-2 flex items-center gap-1">
        <button class="side-action" :title="isDark ? '切换浅色主题' : '切换深色主题'" @click="toggleTheme">
          <el-icon><component :is="isDark ? Sunny : Moon" /></el-icon>
          <span>{{ isDark ? '浅色' : '深色' }}</span>
        </button>
        <button class="nav-item flex-1" :class="{ 'is-active': route.path === '/settings' }" @click="go('/settings')">
          <el-icon><Setting /></el-icon>
          <span>设置</span>
        </button>
      </div>

      <div class="mt-2 px-2 text-[10px] text-[var(--app-muted)]">{{ versionText }}</div>
    </div>
  </aside>
</template>

<style scoped>
.nav-group-label {
  padding: 4px 10px 8px;
  font-size: 10px;
  font-weight: 600;
  letter-spacing: 0.08em;
  color: var(--app-muted);
  text-transform: uppercase;
}
.nav-item {
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
  height: 38px;
  padding: 0 10px;
  margin-bottom: 3px;
  border-radius: 8px;
  font-size: 13px;
  color: var(--app-muted);
  text-align: left;
  transition: background 0.15s ease, color 0.15s ease;
}
.nav-item .el-icon { font-size: 16px; flex: none; }
.nav-item:hover { background: var(--app-highlight); color: var(--app-text); }
.nav-item.is-active {
  background: color-mix(in srgb, var(--el-color-primary) 14%, transparent);
  color: var(--el-color-primary);
  font-weight: 600;
}
.status-block {
  border-radius: 8px;
  background: var(--app-surface-2);
  padding: 8px 10px;
  display: flex;
  flex-direction: column;
  gap: 4px;
  font-size: 11px;
  color: var(--app-muted);
}
.status-row { display: flex; align-items: center; gap: 6px; min-width: 0; }
.status-dot { width: 6px; height: 6px; border-radius: 50%; flex: none; }
.status-dot.online { background: var(--color-success); }
.status-dot.idle { background: var(--color-rarity-3); }
.side-action {
  display: flex;
  align-items: center;
  gap: 5px;
  height: 38px;
  padding: 0 10px;
  border-radius: 8px;
  font-size: 12px;
  color: var(--app-muted);
  transition: background 0.15s ease, color 0.15s ease;
}
.side-action:hover { background: var(--app-highlight); color: var(--app-text); }
</style>
