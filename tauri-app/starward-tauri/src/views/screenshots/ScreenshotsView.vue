<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import FeatureBlock from '@/components/FeatureBlock.vue'
import { api } from '@/types/ipc'
import type { ScreenshotEntry, ScreenshotItem } from '@/types/models'

const selected = ref<string[]>([])
const filter = ref('all')
const scanned = ref<ScreenshotEntry[]>([])
const scanMessage = ref<string | null>(null)

const mockItems = computed<ScreenshotItem[]>(() =>
  Array.from({ length: 12 }, (_, i) => ({
    path: `C:/Games/Screenshots/IMG_2026031${i}.png`,
    fileName: `IMG_2026031${i}.png`,
    gameId: 'hk4e_cn',
    createdAt: `2026-03-${String(10 + i).padStart(2, '0')} 14:2${i}`,
    isFavorite: i === 2,
    url: '',
  })),
)

const items = computed<ScreenshotItem[]>(() => {
  if (scanned.value.length) {
    return scanned.value.map((entry, index) => ({
      path: entry.path,
      fileName: entry.fileName,
      gameId: null,
      createdAt: entry.createdAt ?? `文件 ${index + 1}`,
      isFavorite: false,
      url: `file:///${entry.path.replace(/\\/g, '/')}`,
    }))
  }
  return mockItems.value
})

async function refresh() {
  try {
    const paths = await api.getDataPaths()
    scanned.value = await api.scanScreenshots(paths.screenshotDir)
    scanMessage.value = scanned.value.length
      ? `已扫描 ${scanned.value.length} 个真实截图文件`
      : '独立截图目录为空，显示结构化模拟数据'
  } catch (e) {
    scanMessage.value = `扫描失败：${String(e)}`
  }
}

onMounted(refresh)

const visible = computed(() =>
  filter.value === 'favorite' ? items.value.filter((item) => item.isFavorite) : items.value,
)

function toggle(path: string) {
  selected.value = selected.value.includes(path)
    ? selected.value.filter((item) => item !== path)
    : [...selected.value, path]
}
</script>

<template>
  <FeatureBlock
    title="截图管理"
    subtitle="目录扫描、日期分组、多选、预览与文件操作"
    status="partial"
    note="当前扫描新项目独立截图目录；目录为空时显示结构化模拟数据。真实截图捕获与批量转换仍为 Placeholder。"
  >
    <div class="toolbar">
      <button class="secondary-button" @click="refresh">刷新目录</button>
      <button class="secondary-button" :class="{ active: filter === 'all' }" @click="filter = 'all'">全部</button>
      <button class="secondary-button" :class="{ active: filter === 'favorite' }" @click="filter = 'favorite'">收藏</button>
      <button class="secondary-button" :class="{ active: filter === 'favorite' }" @click="filter = 'favorite'">收藏</button>
      <button class="secondary-button">管理目录</button>
      <button class="secondary-button">批量转换</button>
      <button class="primary-button" @click="$router.push('/tools/capture-info')">测试截图</button>
      <span class="muted">已选 {{ selected.length }} · {{ scanMessage ?? '正在扫描' }}</span>
    </div>
    <div class="screenshot-grid">
      <button
        v-for="item in visible"
        :key="item.path"
        class="screenshot-card"
        :class="{ selected: selected.includes(item.path) }"
        @click="toggle(item.path)"
        @dblclick="$router.push('/tools/image-viewer')"
      >
        <div class="screenshot-card__thumb"></div>
        <span>{{ item.fileName }}</span>
        <small class="muted">{{ item.createdAt }}</small>
      </button>
    </div>
  </FeatureBlock>
</template>

<style scoped lang="scss">
.toolbar {
  display: flex;
  gap: 8px;
  align-items: center;
  margin-bottom: 16px;
}

.screenshot-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
  gap: 12px;
}

.screenshot-card {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 8px;
  border: 1px solid var(--border);
  border-radius: 10px;
  background: rgba(255, 255, 255, 0.06);
  cursor: pointer;
  text-align: left;

  &.selected {
    border-color: var(--accent);
    background: rgba(214, 184, 150, 0.18);
  }
}

.screenshot-card__thumb {
  aspect-ratio: 16 / 9;
  border-radius: 6px;
  background: linear-gradient(135deg, rgba(124, 160, 110, 0.7), rgba(46, 60, 50, 0.9));
}
</style>
