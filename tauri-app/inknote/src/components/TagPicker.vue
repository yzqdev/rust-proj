<script setup lang="ts">
import { onMounted, reactive, toRefs } from 'vue'
import { ElMessage } from 'element-plus'
import { api } from '../api'
import type { TagInfo } from '../shared/types'

const props = defineProps<{
  selected: TagInfo[]
}>()

const emit = defineEmits<{
  (e: 'change', tags: TagInfo[]): void
}>()

const state = reactive({
  visible: false,
  newName: '',
  tags: [] as TagInfo[]
})

const { visible, newName, tags } = toRefs(state)

onMounted(async () => {
  try {
    state.tags = await api.tags.list()
  } catch {
    state.tags = []
  }
})

function toggle(tag: TagInfo): void {
  const exists = props.selected.some((t) => t.id === tag.id)
  const next = exists ? props.selected.filter((t) => t.id !== tag.id) : [...props.selected, tag]
  emit('change', next)
}

async function createTag(): Promise<void> {
  const name = state.newName.trim()
  if (!name) return
  try {
    const tag = await api.tags.create(name, '#4c6ef5')
    state.newName = ''
    if (!state.tags.some((t) => t.id === tag.id)) state.tags.push(tag)
    if (!props.selected.some((t) => t.id === tag.id)) emit('change', [...props.selected, tag])
  } catch (error) {
    ElMessage.error(`创建标签失败: ${error instanceof Error ? error.message : String(error)}`)
  }
}
</script>

<template>
  <el-popover v-model:visible="visible" width="260" trigger="click" placement="bottom-end">
    <template #reference>
      <slot />
    </template>
    <div class="max-h-[220px] overflow-auto flex flex-col gap-0.5">
      <div
        v-for="tag in tags"
        :key="tag.id"
        class="tag-row"
        :class="{ 'tag-row-active': selected.some((t) => t.id === tag.id) }"
        @click="toggle(tag)"
      >
        <span class="tag-dot" :style="{ background: tag.color }" />
        <span>{{ tag.name }}</span>
        <span v-if="selected.some((t) => t.id === tag.id)" class="ml-auto text-xs" style="color: var(--ink-accent)">✓</span>
      </div>
      <div v-if="tags.length === 0" class="text-xs ink-text-3 px-1 py-2">暂无标签,在下方创建</div>
    </div>
    <div class="flex gap-1.5 mt-2">
      <el-input v-model="newName" size="small" placeholder="新标签名" @keydown.enter="createTag" />
      <el-button size="small" type="primary" @click="createTag">添加</el-button>
    </div>
  </el-popover>
</template>

<style scoped>
.tag-row {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 5px 8px;
  border-radius: 6px;
  cursor: pointer;
  font-size: 13px;
}

.tag-row:hover {
  background: var(--el-fill-color-light);
}

.tag-row-active {
  background: color-mix(in srgb, var(--ink-accent) 10%, transparent);
}

.tag-dot {
  width: 9px;
  height: 9px;
  border-radius: 50%;
  flex-shrink: 0;
}
</style>
