import { reactive, toRefs } from 'vue'
import { defineStore } from 'pinia'
import { ElMessage } from 'element-plus'
import { api } from '../api'
import type { Task, TaskFilter } from '../shared/types'

interface TaskState {
  tasks: Task[]
  loading: boolean
  filter: TaskFilter
}

export const useTaskStore = defineStore('task', () => {
  const state = reactive<TaskState>({
    tasks: [],
    loading: false,
    filter: {}
  })

  async function load(): Promise<void> {
    state.loading = true
    try {
      state.tasks = await api.tasks.list(state.filter)
    } catch (error) {
      ElMessage.error(`加载任务失败: ${error instanceof Error ? error.message : String(error)}`)
    } finally {
      state.loading = false
    }
  }

  async function create(payload: { title: string; priority?: 0 | 1 | 2 | 3; dueDate?: number | null; parentId?: number | null; docId?: number | null }): Promise<void> {
    try {
      await api.tasks.create(payload)
      await load()
    } catch (error) {
      ElMessage.error(`创建任务失败: ${error instanceof Error ? error.message : String(error)}`)
    }
  }

  async function updateStatus(id: number, status: Task['status']): Promise<void> {
    try {
      await api.tasks.setStatus(id, status)
      await load()
    } catch (error) {
      ElMessage.error(`更新失败: ${error instanceof Error ? error.message : String(error)}`)
    }
  }

  async function update(id: number, patch: { title?: string; priority?: 0 | 1 | 2 | 3; dueDate?: number | null; notes?: string }): Promise<void> {
    try {
      await api.tasks.update(id, patch)
      await load()
    } catch (error) {
      ElMessage.error(`更新失败: ${error instanceof Error ? error.message : String(error)}`)
    }
  }

  async function remove(id: number): Promise<void> {
    try {
      await api.tasks.remove(id)
      ElMessage.success('任务已删除')
      await load()
    } catch (error) {
      ElMessage.error(`删除失败: ${error instanceof Error ? error.message : String(error)}`)
    }
  }

  return { ...toRefs(state), load, create, updateStatus, update, remove }
})
