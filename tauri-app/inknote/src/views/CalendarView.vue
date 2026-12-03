<script setup lang="ts">
import { computed, onMounted, reactive, toRefs, watch } from 'vue'
import { useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
import { api } from '../api'
import { dayjs, PRIORITY_META, formatDay } from '../utils/format'
import type { CalendarRangeData } from '../shared/types'

const router = useRouter()

const state = reactive({
  cursor: dayjs().format('YYYY-MM'),
  data: null as CalendarRangeData | null,
  loading: false,
  selectedDay: dayjs().format('YYYY-MM-DD')
})

const { cursor } = toRefs(state)

const WEEK_LABELS = ['一', '二', '三', '四', '五', '六', '日']

interface CalendarCell {
  day: string
  inMonth: boolean
  isToday: boolean
  tasks: CalendarRangeData['tasks']
  notes: CalendarRangeData['notes']
}

const cells = computed<CalendarCell[]>(() => {
  const monthStart = dayjs(state.cursor + '-01')
  const firstWeekday = (monthStart.day() + 6) % 7 // 周一为 0
  const gridStart = monthStart.subtract(firstWeekday, 'day')
  const result: CalendarCell[] = []
  for (let i = 0; i < 42; i++) {
    const d = gridStart.add(i, 'day')
    const day = d.format('YYYY-MM-DD')
    const isCurrentMonth = d.month() === monthStart.month()
    result.push({
      day,
      inMonth: isCurrentMonth,
      isToday: day === dayjs().format('YYYY-MM-DD'),
      tasks: (state.data?.tasks ?? []).filter((t) => t.dueDate && dayjs(t.dueDate).format('YYYY-MM-DD') === day),
      notes: (state.data?.notes ?? []).filter((n) => dayjs(n.createdAt).format('YYYY-MM-DD') === day)
    })
  }
  return result
})

const selectedItems = computed(() => {
  const day = state.selectedDay
  return {
    tasks: (state.data?.tasks ?? []).filter((t) => t.dueDate && dayjs(t.dueDate).format('YYYY-MM-DD') === day),
    notes: (state.data?.notes ?? []).filter((n) => dayjs(n.createdAt).format('YYYY-MM-DD') === day)
  }
})

onMounted(() => void load())

watch(cursor, () => void load())

async function load(): Promise<void> {
  state.loading = true
  const start = dayjs(state.cursor + '-01').subtract(7, 'day').valueOf()
  const end = dayjs(state.cursor + '-01').add(1, 'month').add(7, 'day').valueOf()
  try {
    state.data = await api.calendar.range(start, end)
  } catch (error) {
    ElMessage.error(`加载日历失败: ${error instanceof Error ? error.message : String(error)}`)
  } finally {
    state.loading = false
  }
}

function prevMonth(): void {
  state.cursor = dayjs(state.cursor + '-01').subtract(1, 'month').format('YYYY-MM')
}

function nextMonth(): void {
  state.cursor = dayjs(state.cursor + '-01').add(1, 'month').format('YYYY-MM')
}

function today(): void {
  state.cursor = dayjs().format('YYYY-MM')
  state.selectedDay = dayjs().format('YYYY-MM-DD')
}

function openDoc(id: number): void {
  void router.push({ path: '/library', query: { doc: String(id) } })
}
</script>

<template>
  <div class="h-full overflow-auto">
    <div class="max-w-[1040px] mx-auto px-9 py-7">
      <div class="flex items-center justify-between mb-5">
        <div>
          <h1 class="text-[20px] font-bold leading-tight">日历</h1>
          <p class="text-[13px] ink-text-2 mt-0.5">任务截止与文档时间线</p>
        </div>
        <div class="flex items-center gap-2">
          <el-button size="small" @click="prevMonth">←</el-button>
          <span class="font-bold text-[15px] w-28 text-center">{{ state.cursor }}</span>
          <el-button size="small" @click="nextMonth">→</el-button>
          <el-button size="small" @click="today">今天</el-button>
        </div>
      </div>

      <div class="grid grid-cols-[1fr_300px] gap-5">
        <!-- 月视图 -->
        <div class="ink-surface p-3">
          <div class="grid grid-cols-7 mb-1">
            <div v-for="label in WEEK_LABELS" :key="label" class="text-center text-xs ink-text-3 py-1">{{ label }}</div>
          </div>
          <div class="grid grid-cols-7">
            <div
              v-for="cell in cells"
              :key="cell.day"
              class="cal-cell"
              :class="{
                'cal-cell-dim': !cell.inMonth,
                'cal-cell-today': cell.isToday,
                'cal-cell-selected': cell.day === state.selectedDay
              }"
              @click="state.selectedDay = cell.day"
            >
              <div class="text-[12.5px] font-medium" :class="cell.isToday ? 'text-[var(--ink-accent)]' : ''">
                {{ Number(cell.day.slice(-2)) }}
              </div>
              <div class="flex flex-col gap-0.5 mt-0.5 overflow-hidden">
                <div
                  v-for="task in cell.tasks.slice(0, 2)"
                  :key="task.id"
                  class="cal-task"
                  :class="{ 'cal-task-done': task.status === 'done' }"
                  :title="task.title"
                >
                  {{ task.title }}
                </div>
                <div v-for="note in cell.notes.slice(0, 2)" :key="note.id" class="cal-note" :title="note.title" @click.stop="openDoc(note.id)">
                  📄 {{ note.title }}
                </div>
                <div v-if="cell.tasks.length + cell.notes.length > 4" class="text-[10px] ink-text-3">+{{ cell.tasks.length + cell.notes.length - 4 }}</div>
              </div>
            </div>
          </div>
        </div>

        <!-- 选中日详情 -->
        <div class="ink-surface p-4 self-start">
          <h2 class="text-[14px] font-bold mb-3">{{ formatDay(dayjs(state.selectedDay).valueOf()) }}</h2>
          <template v-if="selectedItems.tasks.length === 0 && selectedItems.notes.length === 0">
            <div class="text-[13px] ink-text-3">这一天没有任务和文档</div>
          </template>
          <template v-else>
            <div v-if="selectedItems.tasks.length" class="mb-3">
              <div class="text-xs ink-text-3 mb-1.5">到期任务</div>
              <div v-for="task in selectedItems.tasks" :key="task.id" class="day-row">
                <el-tag :type="PRIORITY_META[task.priority]?.type" size="small" effect="light">{{ PRIORITY_META[task.priority]?.label }}</el-tag>
                <span class="text-[13px]">{{ task.title }}</span>
              </div>
            </div>
            <div v-if="selectedItems.notes.length">
              <div class="text-xs ink-text-3 mb-1.5">新建文档</div>
              <div v-for="note in selectedItems.notes" :key="note.id" class="day-row cursor-pointer" @click="openDoc(note.id)">
                📄 <span class="text-[13px]">{{ note.title }}</span>
              </div>
            </div>
          </template>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.cal-cell {
  min-height: 84px;
  border: 1px solid var(--ink-border);
  border-radius: 6px;
  margin: 1px;
  padding: 4px 5px;
  cursor: pointer;
  transition: background 120ms;
  overflow: hidden;
}

.cal-cell:hover {
  background: var(--el-fill-color-light);
}

.cal-cell-dim {
  opacity: 0.45;
}

.cal-cell-today {
  background: color-mix(in srgb, var(--ink-accent) 7%, transparent);
}

.cal-cell-selected {
  border-color: var(--ink-accent);
  background: color-mix(in srgb, var(--ink-accent) 10%, transparent);
}

.cal-task {
  font-size: 10.5px;
  background: color-mix(in srgb, var(--el-color-warning) 18%, transparent);
  border-radius: 3px;
  padding: 0 3px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.cal-task-done {
  text-decoration: line-through;
  opacity: 0.55;
}

.cal-note {
  font-size: 10.5px;
  background: color-mix(in srgb, var(--ink-accent) 12%, transparent);
  border-radius: 3px;
  padding: 0 3px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.day-row {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 4px 0;
}
</style>
