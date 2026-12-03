<script setup lang="ts">
import { onMounted, reactive, toRefs } from 'vue'
import { useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
import { api, emitAction } from '../api'
import { formatRelative } from '../utils/format'
import { PRIORITY_META } from '../utils/format'
import type { DashboardData } from '../shared/types'

const router = useRouter()

const state = reactive({
  data: null as DashboardData | null,
  loading: true
})

const { data, loading } = toRefs(state)

onMounted(async () => {
  try {
    state.data = await api.dashboard.get()
  } catch (error) {
    ElMessage.error(`加载工作台失败: ${error instanceof Error ? error.message : String(error)}`)
  } finally {
    state.loading = false
  }
})

function openDoc(id: number): void {
  void router.push({ path: '/library', query: { doc: String(id) } })
}

function quickDoc(): void {
  void router.push('/library')
  setTimeout(() => emitAction('new-doc'), 80)
}

function quickTask(): void {
  void router.push('/tasks')
  setTimeout(() => emitAction('new-task'), 80)
}
</script>

<template>
  <div class="h-full overflow-auto">
    <div class="max-w-[980px] mx-auto px-9 py-7">
      <div class="flex items-center justify-between flex-wrap gap-4 mb-6">
        <div>
          <h1 class="text-[20px] font-bold leading-tight">工作台</h1>
          <p class="text-[13px] ink-text-2 mt-0.5">最近的内容、今天的任务与快捷入口</p>
        </div>
        <div class="flex gap-2">
          <el-button type="primary" @click="quickDoc">新建笔记</el-button>
          <el-button @click="quickTask">新建任务</el-button>
        </div>
      </div>

      <div v-if="loading" class="ink-loading"><span class="ink-spinner" /></div>

      <template v-else-if="data">
        <!-- 统计条 -->
        <div class="grid grid-cols-4 gap-3 mb-6">
          <div v-for="stat in [
            { label: '文档', value: data.stats.docs },
            { label: '任务', value: data.stats.tasks },
            { label: '已完成', value: data.stats.doneTasks },
            { label: '资源', value: data.stats.resources }
          ]" :key="stat.label" class="ink-surface px-4 py-3">
            <div class="text-xs ink-text-2">{{ stat.label }}</div>
            <div class="text-[24px] font-bold leading-tight mt-1">{{ stat.value }}</div>
          </div>
        </div>

        <div class="grid grid-cols-2 gap-5">
          <!-- 今日任务 -->
          <section class="ink-surface p-4">
            <h2 class="text-[13px] font-bold ink-text-2 mb-3">今日到期</h2>
            <el-empty v-if="data.todayTasks.length === 0" description="今天没有到期任务" :image-size="56" />
            <div v-for="task in data.todayTasks" :key="task.id" class="dash-row">
              <el-tag :type="PRIORITY_META[task.priority]?.type ?? 'info'" size="small" effect="light">
                {{ PRIORITY_META[task.priority]?.label ?? '中' }}
              </el-tag>
              <span class="text-[13px] truncate">{{ task.title }}</span>
            </div>
          </section>

          <!-- 即将到期 -->
          <section class="ink-surface p-4">
            <h2 class="text-[13px] font-bold ink-text-2 mb-3">未来 7 天</h2>
            <el-empty v-if="data.upcomingTasks.length === 0" description="暂无即将到期任务" :image-size="56" />
            <div v-for="task in data.upcomingTasks" :key="task.id" class="dash-row">
              <span class="text-xs ink-text-3 w-20">{{ task.dueDate ? formatRelative(task.dueDate) : '' }}</span>
              <span class="text-[13px] truncate">{{ task.title }}</span>
            </div>
          </section>

          <!-- 最近编辑 -->
          <section class="ink-surface p-4">
            <div class="flex items-center justify-between mb-3">
              <h2 class="text-[13px] font-bold ink-text-2">最近编辑</h2>
              <el-button link size="small" @click="router.push('/library')">查看全部</el-button>
            </div>
            <el-empty v-if="data.recentDocs.length === 0" description="还没有文档" :image-size="56" />
            <div v-for="doc in data.recentDocs" :key="doc.id" class="dash-row" @click="openDoc(doc.id)">
              <span class="text-[13px] truncate flex-1">{{ doc.title }}</span>
              <span class="text-xs ink-text-3">{{ formatRelative(doc.updatedAt) }}</span>
            </div>
          </section>

          <!-- 收藏 -->
          <section class="ink-surface p-4">
            <h2 class="text-[13px] font-bold ink-text-2 mb-3">收藏</h2>
            <el-empty v-if="data.favoriteDocs.length === 0" description="收藏文档后会显示在这里" :image-size="56" />
            <div v-for="doc in data.favoriteDocs" :key="doc.id" class="dash-row" @click="openDoc(doc.id)">
              <span class="text-[13px] truncate flex-1">{{ doc.title }}</span>
            </div>
          </section>
        </div>
      </template>
    </div>
  </div>
</template>

<style scoped>
.dash-row {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 6px 8px;
  border-radius: 8px;
  cursor: pointer;
  min-width: 0;
}

.dash-row:hover {
  background: var(--el-fill-color-light);
}

.ink-spinner {
  width: 20px;
  height: 20px;
  border: 2px solid color-mix(in srgb, var(--ink-accent) 25%, transparent);
  border-top-color: var(--ink-accent);
  border-radius: 50%;
  animation: spin 0.7s linear infinite;
}

@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}
</style>
