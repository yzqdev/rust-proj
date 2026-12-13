<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import FeatureBlock from '@/components/FeatureBlock.vue'
import { api } from '@/types/ipc'
import { useAppStore } from '@/stores/app'
import type { PlaySession } from '@/types/models'

const app = useAppStore()
const sessions = ref<PlaySession[]>([])
const message = ref('读取本地游戏时长会话…')

function formatTime(value: string | null) {
  if (!value) return '—'
  const date = new Date(value)
  return Number.isNaN(date.getTime()) ? value : date.toLocaleString('zh-CN')
}

const totalSeconds = computed(() =>
  sessions.value.reduce((sum, item) => sum + item.durationSeconds, 0),
)

async function refresh() {
  try {
    sessions.value = await api.listPlaySessions()
    message.value = sessions.value.length
      ? `共 ${sessions.value.length} 条真实时长记录`
      : '暂无真实时长记录；记录游戏会话后将显示在此'
  } catch (e) {
    message.value = `读取失败：${String(e)}`
  }
}

async function addDemoSession() {
  await api.recordPlaySession(app.currentGameId, 27 * 60)
  await refresh()
}

onMounted(refresh)
</script>

<template>
  <FeatureBlock
    title="游戏时长统计"
    subtitle="日历热力图 / 柱状图 / 会话列表"
    status="partial"
    note="会话列表来自独立 SQLite；原版图表样式待逐项还原。添加记录按钮会写入真实时长表。"
  >
    <div class="toolbar">
      <button class="secondary-button" @click="refresh">刷新</button>
      <button class="primary-button" @click="addDemoSession">添加 27 分钟会话</button>
      <span class="muted">{{ message }}</span>
    </div>
    <div class="summary glass-panel">
      <strong>{{ Math.floor(totalSeconds / 3600) }}h {{ Math.floor((totalSeconds % 3600) / 60) }}m</strong>
      <span class="muted">累计时长（真实记录）</span>
    </div>
    <div class="heatmap glass-panel">
      <span v-for="n in 28" :key="n" class="heat-cell" :class="{ filled: n % 5 === 0 }"></span>
    </div>
    <div class="session-list glass-panel">
      <div v-if="!sessions.length" class="muted empty">暂无会话</div>
      <div v-for="session in sessions" :key="session.id" class="list-row">
        <div>
          <strong>{{ session.gameId }}</strong>
          <div class="muted">{{ formatTime(session.startedAt) }}</div>
        </div>
        <span>{{ Math.floor(session.durationSeconds / 60) }} 分钟</span>
      </div>
    </div>
  </FeatureBlock>
</template>

<style scoped lang="scss">
.toolbar { display: flex; gap: 8px; align-items: center; margin-bottom: 14px; }
.summary { padding: 18px; display: flex; flex-direction: column; gap: 4px; margin-bottom: 14px; strong { font-size: 28px; } }
.heatmap { padding: 14px; display: grid; grid-template-columns: repeat(14, 1fr); gap: 6px; margin-bottom: 14px; }
.heat-cell { height: 20px; border-radius: 4px; background: rgba(255,255,255,.08); &.filled { background: var(--accent); } }
.session-list { padding: 8px 16px; }
.empty { padding: 20px; text-align: center; }
</style>
