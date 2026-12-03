<script setup lang="ts">
import { reactive, toRefs, watch } from 'vue'
import { useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
import { Search } from '@element-plus/icons-vue'
import { api } from '../api'
import type { SearchResults, TagInfo } from '../shared/types'

const props = defineProps<{ modelValue: boolean }>()
const emit = defineEmits<{ (e: 'update:modelValue', value: boolean): void }>()

const router = useRouter()

const state = reactive({
  query: '',
  results: null as SearchResults | null,
  searching: false,
  history: [] as string[]
})

const { query, results, searching, history } = toRefs(state)

watch(
  () => props.modelValue,
  async (visible) => {
    if (visible) {
      try {
        state.history = await api.search.history()
      } catch {
        state.history = []
      }
    } else {
      state.query = ''
      state.results = null
    }
  }
)

let searchTimer: number | undefined
watch(query, (value) => {
  window.clearTimeout(searchTimer)
  if (!value.trim()) {
    state.results = null
    return
  }
  searchTimer = window.setTimeout(() => void doSearch(), 220)
})

async function doSearch(): Promise<void> {
  const q = state.query.trim()
  if (!q) return
  state.searching = true
  try {
    state.results = await api.search.global(q)
    await api.search.addHistory(q)
  } catch (error) {
    ElMessage.error(`搜索失败: ${error instanceof Error ? error.message : String(error)}`)
  } finally {
    state.searching = false
  }
}

async function clearHistory(): Promise<void> {
  try {
    await api.search.clearHistory()
    state.history = []
  } catch (error) {
    ElMessage.error(`清空历史失败: ${error instanceof Error ? error.message : String(error)}`)
  }
}

async function openDoc(id: number): Promise<void> {
  emit('update:modelValue', false)
  await router.push({ path: '/library', query: { doc: String(id) } })
}

async function openTag(tag: TagInfo): Promise<void> {
  emit('update:modelValue', false)
  await router.push({ path: '/library', query: { tagId: String(tag.id) } })
}
</script>

<template>
  <el-dialog
    :model-value="modelValue"
    width="620px"
    top="8vh"
    :show-close="false"
    class="search-dialog"
    @update:model-value="emit('update:modelValue', $event)"
  >
    <template #header>
      <div class="flex items-center gap-2">
        <el-icon :size="16" color="var(--ink-accent)"><Search /></el-icon>
        <input
          v-model="query"
          class="search-input"
          type="text"
          placeholder="搜索文档、任务、标签…(标题与全文)"
          autofocus
        />
      </div>
    </template>

    <!-- 搜索历史 -->
    <div v-if="!results && history.length > 0" class="mb-2">
      <div class="flex items-center justify-between mb-1.5">
        <span class="text-xs ink-text-3">最近搜索</span>
        <el-button link size="small" @click="clearHistory">清空</el-button>
      </div>
      <div class="flex flex-wrap gap-1.5">
        <el-tag
          v-for="item in history"
          :key="item"
          size="small"
          class="cursor-pointer"
          @click="query = item"
        >
          {{ item }}
        </el-tag>
      </div>
    </div>

    <div v-if="searching" class="ink-loading"><span class="spinner" /></div>

    <template v-else-if="results">
      <el-empty v-if="results.docs.length === 0 && results.tasks.length === 0 && results.tags.length === 0" description="没有匹配的结果" :image-size="80" />

      <div v-if="results.docs.length > 0" class="mb-3">
        <div class="text-xs ink-text-3 mb-1.5">文档({{ results.docs.length }})</div>
        <div
          v-for="doc in results.docs"
          :key="doc.id"
          class="search-hit"
          @click="openDoc(doc.id)"
        >
          <div class="font-medium text-[13px]">{{ doc.title }}</div>
          <div class="text-xs ink-text-3" v-html="doc.excerpt"></div>
        </div>
      </div>

      <div v-if="results.tasks.length > 0" class="mb-3">
        <div class="text-xs ink-text-3 mb-1.5">任务({{ results.tasks.length }})</div>
        <div v-for="task in results.tasks" :key="task.id" class="search-hit" @click="emit('update:modelValue', false); router.push('/tasks')">
          <div class="text-[13px]">{{ task.title }}</div>
        </div>
      </div>

      <div v-if="results.tags.length > 0">
        <div class="text-xs ink-text-3 mb-1.5">标签</div>
        <div class="flex flex-wrap gap-1.5">
          <el-tag v-for="tag in results.tags" :key="tag.id" size="small" class="cursor-pointer" @click="openTag(tag)">
            {{ tag.name }}
          </el-tag>
        </div>
      </div>
    </template>
  </el-dialog>
</template>

<style scoped>
.search-input {
  flex: 1;
  border: none;
  outline: none;
  background: transparent;
  font-size: 15px;
  color: var(--ink-text-1);
}

.search-hit {
  padding: 8px 12px;
  border-radius: 8px;
  cursor: pointer;
  transition: background 120ms;
}

.search-hit:hover {
  background: var(--el-fill-color-light);
}

.spinner {
  width: 18px;
  height: 18px;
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
