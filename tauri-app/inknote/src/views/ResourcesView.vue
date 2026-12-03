<script setup lang="ts">
import { onMounted, reactive, toRefs } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Search, Upload } from '@element-plus/icons-vue'
import { api } from '../api'
import { formatDay, formatSize } from '../utils/format'
import type { Resource } from '../shared/types'

const state = reactive({
  resources: [] as Resource[],
  loading: true,
  search: '',
  preview: null as Resource | null
})

const { resources, loading } = toRefs(state)

onMounted(() => void load())

async function load(): Promise<void> {
  state.loading = true
  try {
    state.resources = await api.resources.list(state.search)
  } catch (error) {
    ElMessage.error(`加载资源失败: ${error instanceof Error ? error.message : String(error)}`)
  } finally {
    state.loading = false
  }
}

async function importFiles(): Promise<void> {
  try {
    const list = await api.resources.importByDialog()
    if (list.length === 0) {
      ElMessage.info('未选择文件')
      return
    }
    ElMessage.success(`已导入 ${list.length} 个文件`)
    await load()
  } catch (error) {
    ElMessage.error(`导入失败: ${error instanceof Error ? error.message : String(error)}`)
  }
}

async function removeResource(res: Resource): Promise<void> {
  try {
    await ElMessageBox.confirm(`删除资源「${res.name}」?文件会从磁盘一并删除。`, '删除资源', { type: 'warning', confirmButtonText: '删除' })
    await api.resources.remove(res.id)
    ElMessage.success('资源已删除')
    await load()
  } catch {
    // 用户取消
  }
}

function resUrl(res: Resource): string {
  return `inkres://res/${res.id}`
}
</script>

<template>
  <div class="h-full overflow-auto">
    <div class="max-w-[1000px] mx-auto px-9 py-7">
      <div class="flex items-center justify-between flex-wrap gap-3 mb-5">
        <div>
          <h1 class="text-[20px] font-bold leading-tight">资源</h1>
          <p class="text-[13px] ink-text-2 mt-0.5">图片与附件统一管理,文件保存在本地数据目录</p>
        </div>
        <div class="flex items-center gap-2">
          <el-input v-model="state.search" size="small" style="width: 200px" placeholder="搜索文件名" :prefix-icon="Search" clearable @input="load" />
          <el-button size="small" type="primary" :icon="Upload" @click="importFiles">导入文件</el-button>
        </div>
      </div>

      <div v-if="loading" class="ink-loading"><span class="ink-spinner" /></div>
      <el-empty v-else-if="resources.length === 0" description="还没有资源,拖入编辑器或点击导入" />

      <div v-else class="grid grid-cols-[repeat(auto-fill,minmax(150px,1fr))] gap-3">
        <div v-for="res in resources" :key="res.id" class="res-card" @click="state.preview = res">
          <div class="res-thumb">
            <img v-if="res.kind === 'image'" :src="resUrl(res)" loading="lazy" />
            <span v-else class="text-2xl">📄</span>
          </div>
          <div class="px-2.5 py-2">
            <div class="text-[12.5px] font-medium truncate" :title="res.name">{{ res.name }}</div>
            <div class="text-[11px] ink-text-3 flex items-center justify-between mt-0.5">
              <span>{{ formatSize(res.size) }}</span>
              <span>{{ formatDay(res.createdAt) }}</span>
            </div>
          </div>
          <div class="res-actions">
            <el-button size="small" link @click.stop="api.resources.open(res.id)">打开</el-button>
            <el-button size="small" link type="danger" @click.stop="removeResource(res)">删除</el-button>
          </div>
        </div>
      </div>
    </div>

    <!-- 预览 -->
    <el-dialog :model-value="!!state.preview" :title="state.preview?.name" width="720px" @update:model-value="state.preview = null">
      <template v-if="state.preview">
        <img v-if="state.preview.kind === 'image'" :src="resUrl(state.preview)" class="max-w-full mx-auto" />
        <div v-else class="text-center py-8">
          <div class="text-5xl mb-3">📄</div>
          <div class="ink-text-2 text-sm">{{ state.preview.name }} · {{ formatSize(state.preview.size) }}</div>
          <el-button class="mt-3" @click="api.resources.open(state.preview!.id)">用系统默认程序打开</el-button>
        </div>
        <div class="text-xs ink-text-3 mt-2">
          引用于 {{ state.preview.docCount ?? 0 }} 篇文档 · 引用语法:inkres://res/{{ state.preview.id }}
        </div>
      </template>
    </el-dialog>
  </div>
</template>

<style scoped>
.res-card {
  background: var(--ink-surface);
  border: 1px solid var(--ink-border);
  border-radius: 10px;
  overflow: hidden;
  cursor: pointer;
  transition: border-color 120ms, transform 120ms;
}

.res-card:hover {
  border-color: var(--ink-accent);
}

.res-thumb {
  height: 100px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--ink-bg);
  overflow: hidden;
}

.res-thumb img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.res-actions {
  display: none;
  justify-content: center;
  gap: 4px;
  padding-bottom: 6px;
}

.res-card:hover .res-actions {
  display: flex;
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
