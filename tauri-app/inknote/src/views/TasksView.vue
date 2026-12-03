<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Plus } from '@element-plus/icons-vue'
import { useTaskStore } from '../stores/taskStore'
import { onAction } from '../api'
import { PRIORITY_META, dayjs, formatDay } from '../utils/format'
import type { Task, TaskStatus } from '../shared/types'

const store = useTaskStore()

const state = reactive({
  viewMode: 'list' as 'list' | 'board',
  statusFilter: '' as '' | TaskStatus,
  quickTitle: '',
  quickPriority: 1 as 0 | 1 | 2 | 3,
  quickDue: null as string | null,
  editorVisible: false,
  editingTask: null as Task | null,
  editorTitle: '',
  editorNotes: '',
  editorPriority: 1 as 0 | 1 | 2 | 3,
  editorDue: null as string | null
})

const COLUMNS: Array<{ status: TaskStatus; label: string }> = [
  { status: 'todo', label: '待办' },
  { status: 'doing', label: '进行中' },
  { status: 'done', label: '已完成' }
]

onMounted(() => {
  void store.load()
  void onAction('new-task', () => {
    state.editingTask = null
    state.editorTitle = ''
    state.editorNotes = ''
    state.editorPriority = 1
    state.editorDue = null
    state.editorVisible = true
  })
})

watch(() => state.statusFilter, () => void store.load())

// 列表视图下的展示扁平化(父任务 + 子任务缩进)
const flatList = computed(() => store.tasks)

async function quickAdd(): Promise<void> {
  const title = state.quickTitle.trim()
  if (!title) return
  await store.create({
    title,
    priority: state.quickPriority,
    dueDate: state.quickDue ? dayjs(state.quickDue).valueOf() : null
  })
  state.quickTitle = ''
}

async function setStatus(task: Task, status: TaskStatus): Promise<void> {
  await store.updateStatus(task.id, status)
}

async function openEditor(task: Task | null): Promise<void> {
  state.editingTask = task
  state.editorTitle = task?.title ?? ''
  state.editorNotes = task?.notes ?? ''
  state.editorPriority = task?.priority ?? 1
  state.editorDue = task?.dueDate ? formatDay(task.dueDate) : null
  state.editorVisible = true
}

async function saveEditor(): Promise<void> {
  const title = state.editorTitle.trim()
  if (!title) {
    ElMessage.warning('任务标题不能为空')
    return
  }
  const dueDate = state.editorDue ? dayjs(state.editorDue).valueOf() : null
  if (state.editingTask) {
    await store.update(state.editingTask.id, { title, notes: state.editorNotes, priority: state.editorPriority, dueDate })
  } else {
    await store.create({ title, priority: state.editorPriority, dueDate })
  }
  state.editorVisible = false
}

async function removeTask(task: Task): Promise<void> {
  try {
    await ElMessageBox.confirm(`删除任务「${task.title}」?子任务会一并删除。`, '删除任务', { type: 'warning', confirmButtonText: '删除' })
    await store.remove(task.id)
  } catch {
    // 用户取消
  }
}

function onDrop(taskId: number, status: TaskStatus): void {
  const task = findTask(taskId)
  if (task && task.status !== status) void setStatus(task, status)
}

function findTask(id: number): Task | null {
  for (const root of store.tasks) {
    if (root.id === id) return root
    for (const child of root.children) {
      if (child.id === id) return child
    }
  }
  return null
}

const dragTaskId = ref<number | null>(null)
const showArchive = ref(false)

const doneCount = computed(() => store.tasks.filter((t) => t.status === 'done').length)

let saveTimer = 0
function keyboardHint(): void {
  window.clearTimeout(saveTimer)
}
onBeforeUnmount(() => window.clearTimeout(saveTimer))
void keyboardHint
</script>

<template>
  <div class="h-full overflow-auto">
    <div class="max-w-[1000px] mx-auto px-9 py-7">
      <div class="flex items-center justify-between flex-wrap gap-3 mb-5">
        <div>
          <h1 class="text-[20px] font-bold leading-tight">任务</h1>
          <p class="text-[13px] ink-text-2 mt-0.5">待办 · 看板 · 截止日期</p>
        </div>
        <div class="flex items-center gap-2">
          <el-radio-group v-model="state.viewMode" size="small">
            <el-radio-button value="list">列表</el-radio-button>
            <el-radio-button value="board">看板</el-radio-button>
          </el-radio-group>
          <el-select v-model="state.statusFilter" size="small" style="width: 110px" clearable placeholder="状态">
            <el-option label="待办" value="todo" />
            <el-option label="进行中" value="doing" />
            <el-option label="已完成" value="done" />
          </el-select>
          <el-button size="small" type="primary" :icon="Plus" @click="openEditor(null)">新建任务</el-button>
        </div>
      </div>

      <!-- 快速添加 -->
      <div class="ink-surface flex items-center gap-2 px-3 py-2.5 mb-5">
        <el-input v-model="state.quickTitle" placeholder="快速添加任务,Enter 确认(Ctrl+T)" class="flex-1" @keydown.enter="quickAdd" />
        <el-select v-model="state.quickPriority" size="small" style="width: 90px">
          <el-option v-for="(meta, value) in PRIORITY_META" :key="value" :label="meta.label" :value="Number(value)" />
        </el-select>
        <el-date-picker v-model="state.quickDue" type="date" size="small" style="width: 130px" placeholder="截止日" value-format="YYYY-MM-DD" />
        <el-button size="small" type="primary" @click="quickAdd">添加</el-button>
      </div>

      <div v-if="store.loading" class="ink-loading"><span class="ink-spinner" /></div>

      <!-- 看板视图 -->
      <div v-else-if="state.viewMode === 'board'" class="grid grid-cols-3 gap-4">
        <div v-for="col in COLUMNS" :key="col.status" class="ink-surface p-3 min-h-[200px]" @dragover.prevent @drop="dragTaskId && onDrop(dragTaskId, col.status)">
          <div class="flex items-center justify-between mb-2 px-1">
            <span class="text-[13px] font-bold">{{ col.label }}</span>
            <span class="text-xs ink-text-3">{{ store.tasks.filter((t) => t.status === col.status).length }}</span>
          </div>
          <div
            v-for="task in store.tasks.filter((t) => t.status === col.status)"
            :key="task.id"
            class="task-card"
            draggable="true"
            @dragstart="dragTaskId = task.id"
            @click="openEditor(task)"
          >
            <div class="flex items-start gap-2">
              <el-tag :type="PRIORITY_META[task.priority]?.type ?? 'info'" size="small" effect="light">{{ PRIORITY_META[task.priority]?.label }}</el-tag>
              <span class="text-[13px] flex-1" :class="{ 'line-through opacity-60': task.status === 'done' }">{{ task.title }}</span>
            </div>
            <div class="flex items-center gap-2 mt-1.5 text-xs ink-text-3">
              <span v-if="task.dueDate">截止 {{ formatDay(task.dueDate) }}</span>
              <span v-if="task.children.length" class="task-child-chip" @click.stop>{{ task.children.filter((c) => c.status === 'done').length }}/{{ task.children.length }} 子任务</span>
            </div>
          </div>
        </div>
      </div>

      <!-- 列表视图 -->
      <template v-else>
        <el-empty v-if="flatList.length === 0" description="暂无任务,用上方输入框快速添加" />
        <div v-for="task in flatList" :key="task.id" class="ink-surface mb-2.5">
          <div class="flex items-center gap-3 px-4 py-3">
            <el-checkbox :model-value="task.status === 'done'" @change="setStatus(task, task.status === 'done' ? 'todo' : 'done')" />
            <el-tag :type="PRIORITY_META[task.priority]?.type ?? 'info'" size="small" effect="light" class="flex-shrink-0">
              {{ PRIORITY_META[task.priority]?.label }}
            </el-tag>
            <span class="text-[14px] flex-1 cursor-pointer" :class="{ 'line-through opacity-60': task.status === 'done' }" @click="openEditor(task)">
              {{ task.title }}
            </span>
            <el-tag v-for="tag in task.tags" :key="tag.id" size="small" effect="plain" class="flex-shrink-0">{{ tag.name }}</el-tag>
            <span v-if="task.dueDate" class="text-xs ink-text-3 flex-shrink-0">截止 {{ formatDay(task.dueDate) }}</span>
            <el-dropdown trigger="click" @command="(cmd: string) => cmd === 'delete' ? removeTask(task) : setStatus(task, cmd as TaskStatus)">
              <span class="ink-text-3 cursor-pointer px-1">⋯</span>
              <template #dropdown>
                <el-dropdown-item command="todo">标记待办</el-dropdown-item>
                <el-dropdown-item command="doing">进行中</el-dropdown-item>
                <el-dropdown-item command="done">完成</el-dropdown-item>
                <el-dropdown-item command="delete" divided>删除</el-dropdown-item>
              </template>
            </el-dropdown>
          </div>
          <!-- 子任务 -->
          <div v-if="task.children.length > 0" class="px-4 pb-3 pl-12 flex flex-col gap-1">
            <div v-for="child in task.children" :key="child.id" class="flex items-center gap-2.5">
              <el-checkbox :model-value="child.status === 'done'" size="small" @change="setStatus(child, child.status === 'done' ? 'todo' : 'done')" />
              <span class="text-[13px]" :class="{ 'line-through opacity-60': child.status === 'done' }">{{ child.title }}</span>
              <button class="child-add" @click="state.editingTask = child; openEditor(child)">编辑</button>
            </div>
          </div>
        </div>
        <div v-if="doneCount > 0 && !showArchive" class="text-center">
          <el-button link size="small" @click="showArchive = true">查看已完成({{ doneCount }})</el-button>
        </div>
      </template>
    </div>

    <!-- 任务编辑弹窗 -->
    <el-dialog v-model="state.editorVisible" :title="state.editingTask ? '编辑任务' : '新建任务'" width="480px">
      <el-form label-position="top">
        <el-form-item label="标题">
          <el-input v-model="state.editorTitle" placeholder="任务标题" @keydown.enter="saveEditor" />
        </el-form-item>
        <el-form-item label="备注">
          <el-input v-model="state.editorNotes" type="textarea" :rows="3" placeholder="备注(可选)" />
        </el-form-item>
        <div class="flex gap-3">
          <el-form-item label="优先级" class="flex-1">
            <el-select v-model="state.editorPriority" style="width: 100%">
              <el-option v-for="(meta, value) in PRIORITY_META" :key="value" :label="meta.label" :value="Number(value)" />
            </el-select>
          </el-form-item>
          <el-form-item label="截止日期" class="flex-1">
            <el-date-picker v-model="state.editorDue" type="date" style="width: 100%" value-format="YYYY-MM-DD" />
          </el-form-item>
        </div>
      </el-form>
      <template #footer>
        <el-button @click="state.editorVisible = false">取消</el-button>
        <el-button type="primary" @click="saveEditor">保存</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<style scoped>
.task-card {
  background: var(--ink-bg);
  border: 1px solid var(--ink-border);
  border-radius: 8px;
  padding: 9px 11px;
  margin-bottom: 8px;
  cursor: pointer;
  transition: transform 120ms, border-color 120ms;
}

.task-card:hover {
  border-color: var(--ink-accent);
}

.task-card:active {
  cursor: grabbing;
}

.child-add {
  border: none;
  background: none;
  color: var(--ink-text-3);
  cursor: pointer;
  font-size: 12px;
  visibility: hidden;
}

*:hover > .child-add {
  visibility: visible;
}

.task-child-chip {
  background: var(--el-fill-color);
  border-radius: 4px;
  padding: 0 6px;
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
