<script setup lang="ts">
import { onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Search, Star, TopRight, Plus, FolderAdd, RefreshRight, Paperclip } from '@element-plus/icons-vue'
import MarkdownEditor from '../components/MarkdownEditor.vue'
import TagPicker from '../components/TagPicker.vue'
import { useLibraryStore } from '../stores/libraryStore'
import { useAppStore } from '../stores/appStore'
import { api, onAction } from '../api'
import { formatFull, formatRelative } from '../utils/format'
import type { DocVersion } from '../shared/types'

const store = useLibraryStore()
const appStore = useAppStore()
const route = useRoute()

const state = reactive({
  folderId: null as number | null,
  showPreview: true,
  editTitle: '',
  editContent: '',
  saveState: 'saved' as 'saved' | 'pending' | 'saving',
  saveTimer: 0,
  versionsVisible: false,
  versions: [] as DocVersion[]
})

const titleInputRef = ref<HTMLInputElement | null>(null)

onMounted(async () => {
  await store.loadSpaces()
  await store.loadTags()
  await applyRouteQuery()
  void onAction('new-doc', () => void handleNewDoc())
  void onAction('open-wikilink', (payload) => void openWikiLink(String(payload)))
  void onAction('data-changed', () => {
    void store.loadDocs()
    if (store.currentDoc) void store.openDoc(store.currentDoc.id)
  })
})

onBeforeUnmount(() => {
  window.clearTimeout(state.saveTimer)
  flushSave()
})

// 路由 query:doc=id / tagId=id
async function applyRouteQuery(): Promise<void> {
  const docId = route.query.doc ? Number(route.query.doc) : 0
  const tagId = route.query.tagId ? Number(route.query.tagId) : 0
  if (docId) {
    const doc = await api.docs.get(docId).catch(() => null)
    if (doc) {
      state.folderId = doc.folderId
      if (doc.spaceId !== store.currentSpaceId) await store.selectSpace(doc.spaceId)
      await store.openDoc(docId)
      syncEditBuffers()
    }
  }
  if (tagId) {
    const doc = store.docs.find((d) => d.tags?.some((t) => t.id === tagId))
    if (doc) await store.openDoc(doc.id)
    syncEditBuffers()
  }
}

function syncEditBuffers(): void {
  state.editTitle = store.currentDoc?.title ?? ''
  state.editContent = store.currentDoc?.content ?? ''
  state.saveState = 'saved'
}

watch(
  () => store.currentDoc?.id,
  () => syncEditBuffers()
)

// ---------- 自动保存 ----------

function scheduleSave(): void {
  state.saveState = 'pending'
  window.clearTimeout(state.saveTimer)
  const interval = appStore.settings?.autosaveIntervalMs ?? 1500
  state.saveTimer = window.setTimeout(() => void doSave(), interval)
}

async function doSave(): Promise<void> {
  const doc = store.currentDoc
  if (!doc) return
  if (state.editTitle === doc.title && state.editContent === doc.content) {
    state.saveState = 'saved'
    return
  }
  state.saveState = 'saving'
  await store.saveDoc(doc.id, state.editTitle.trim() || '未命名', state.editContent)
  state.saveState = 'saved'
}

function flushSave(): void {
  const doc = store.currentDoc
  if (!doc) return
  if (state.saveState !== 'saved' && (state.editTitle !== doc.title || state.editContent !== doc.content)) {
    void store.saveDoc(doc.id, state.editTitle.trim() || '未命名', state.editContent)
  }
}

// ---------- 文档操作 ----------

async function handleNewDoc(): Promise<void> {
  await store.createDoc(state.folderId)
  syncEditBuffers()
  titleInputRef.value?.focus()
}

async function createFolder(): Promise<void> {
  try {
    const { value } = await ElMessageBox.prompt('输入文件夹名称', '新建文件夹', { inputValue: '' })
    const name = value?.trim()
    if (!name) return
    await api.folders.create(store.currentSpaceId, state.folderId, name)
    await store.loadFolders()
    ElMessage.success('文件夹已创建')
  } catch {
    // 用户取消
  }
}

async function renameFolder(id: number, currentName: string): Promise<void> {
  try {
    const { value } = await ElMessageBox.prompt('修改文件夹名称', '重命名', { inputValue: currentName })
    const name = value?.trim()
    if (!name || name === currentName) return
    await api.folders.rename(id, name)
    await store.loadFolders()
  } catch {
    // 用户取消
  }
}

async function deleteFolder(id: number): Promise<void> {
  try {
    await ElMessageBox.confirm('删除文件夹?其下文档将移动到上级目录。', '删除文件夹', { type: 'warning' })
    await api.folders.remove(id)
    if (state.folderId === id) state.folderId = null
    await store.loadFolders()
    await store.loadDocs()
  } catch {
    // 用户取消
  }
}

async function deleteCurrentDoc(): Promise<void> {
  const doc = store.currentDoc
  if (!doc) return
  try {
    await ElMessageBox.confirm(`确定删除「${doc.title}」?该操作不可撤销。`, '删除文档', { type: 'warning', confirmButtonText: '删除' })
    await store.deleteDoc(doc.id)
    syncEditBuffers()
  } catch {
    // 用户取消
  }
}

async function openWikiLink(title: string): Promise<void> {
  const target = await api.docs.resolveByTitle(title)
  if (target) {
    await store.openDoc(target.id)
    syncEditBuffers()
  } else {
    try {
      await ElMessageBox.confirm(`「${title}」不存在,是否创建?`, '创建文档', { type: 'info' })
      await store.createDoc(state.folderId, title)
      syncEditBuffers()
    } catch {
      // 用户取消
    }
  }
}

async function toggleFavorite(): Promise<void> {
  const doc = store.currentDoc
  if (!doc) return
  await store.toggleFavorite(doc)
}

async function togglePinned(): Promise<void> {
  const doc = store.currentDoc
  if (!doc) return
  await store.togglePinned(doc)
}

async function changeTags(tags: unknown): Promise<void> {
  const doc = store.currentDoc
  if (!doc) return
  await store.setDocTags(doc.id, (tags as { id: number }[]).map((t) => t.id))
}

async function showVersions(): Promise<void> {
  const doc = store.currentDoc
  if (!doc) return
  try {
    state.versions = await api.docs.versions(doc.id)
    state.versionsVisible = true
  } catch (error) {
    ElMessage.error(`加载历史失败: ${error instanceof Error ? error.message : String(error)}`)
  }
}

async function restoreVersion(version: DocVersion): Promise<void> {
  const doc = store.currentDoc
  if (!doc) return
  try {
    await ElMessageBox.confirm('恢复此版本?当前内容会先自动快照。', '恢复版本', { type: 'info' })
    const restored = await api.docs.restoreVersion(doc.id, version.id)
    await store.openDoc(doc.id)
    state.editContent = restored.content
    state.editTitle = restored.title
    state.versionsVisible = false
    ElMessage.success('版本已恢复')
  } catch {
    // 用户取消
  }
}

async function importAttachment(): Promise<void> {
  const doc = store.currentDoc
  if (!doc) return
  try {
    const list = await api.resources.importByDialog()
    if (list.length === 0) return
    for (const res of list) {
      await api.resources.attachDoc(doc.id, res.id)
      const isImage = res.kind === 'image'
      const insert = isImage ? `\n![${res.name}](inkres://res/${res.id})\n` : `\n[附件:${res.name}](inkres://res/${res.id})\n`
      state.editContent += insert
    }
    scheduleSave()
    ElMessage.success(`已插入 ${list.length} 个资源`)
  } catch (error) {
    ElMessage.error(`导入失败: ${error instanceof Error ? error.message : String(error)}`)
  }
}

const saveStateText = (): string => {
  if (state.saveState === 'saving') return '保存中…'
  if (state.saveState === 'pending') return '待保存'
  return store.currentDoc ? `已保存 · ${formatRelative(store.currentDoc.updatedAt)}` : ''
}

const wordCount = (): number => state.editContent.length
</script>

<template>
  <div class="flex h-full">
    <!-- 左:目录 + 文档列表 -->
    <div class="w-[260px] flex-shrink-0 flex flex-col border-r min-h-0" :style="{ borderColor: 'var(--ink-border)' }">
      <!-- 知识库切换 -->
      <div class="px-3 pt-3 pb-2">
        <el-select
          :model-value="store.currentSpaceId"
          size="default"
          class="w-full"
          @change="(id: number) => store.selectSpace(id)"
        >
          <el-option v-for="space in store.spaces" :key="space.id" :label="`${space.icon} ${space.name}`" :value="space.id" />
        </el-select>
        <div class="flex gap-1.5 mt-2">
          <el-button size="small" class="flex-1" :icon="Plus" @click="handleNewDoc">新建</el-button>
          <el-button size="small" class="flex-1" :icon="FolderAdd" @click="createFolder">文件夹</el-button>
        </div>
      </div>

      <!-- 文件夹树 -->
      <div class="px-3 max-h-[220px] overflow-auto">
        <div
          class="folder-row"
          :class="{ 'folder-row-active': state.folderId === null }"
          @click="state.folderId = null; store.loadDocs()"
        >
          全部文档
        </div>
        <div v-for="folder in store.folders" :key="folder.id" class="group flex items-center min-w-0">
          <div
            class="folder-row flex-1"
            :class="{ 'folder-row-active': state.folderId === folder.id }"
            @click="state.folderId = folder.id; store.loadDocs()"
          >
            📂 {{ folder.name }}
          </div>
          <el-dropdown trigger="click" size="small" @command="(cmd: string) => cmd === 'rename' ? renameFolder(folder.id, folder.name) : deleteFolder(folder.id)">
            <span class="folder-more ink-text-3">⋯</span>
            <template #dropdown>
              <el-dropdown-item command="rename">重命名</el-dropdown-item>
              <el-dropdown-item command="delete">删除</el-dropdown-item>
            </template>
          </el-dropdown>
        </div>
      </div>

      <!-- 搜索/过滤 -->
      <div class="px-3 py-2 flex gap-1.5 items-center">
        <el-input v-model="store.search" size="small" placeholder="搜索标题" :prefix-icon="Search" clearable @input="store.loadDocs()" />
        <el-tooltip content="只看收藏">
          <el-button size="small" :type="store.onlyFavorite ? 'primary' : 'default'" :icon="Star" @click="store.onlyFavorite = !store.onlyFavorite; store.loadDocs()" />
        </el-tooltip>
      </div>

      <!-- 文档列表 -->
      <div class="flex-1 overflow-auto px-2 pb-3 min-h-0">
        <div v-if="store.docsLoading" class="ink-loading"><span class="ink-spinner" /></div>
        <el-empty v-else-if="store.docs.length === 0" description="没有文档" :image-size="56" />
        <div
          v-for="doc in store.docs"
          :key="doc.id"
          class="doc-row"
          :class="{ 'doc-row-active': store.currentDoc?.id === doc.id }"
          @click="store.openDoc(doc.id); syncEditBuffers()"
        >
          <div class="min-w-0 flex-1">
            <div class="text-[13px] font-medium truncate" :title="doc.title">
              {{ doc.pinned ? '📌 ' : '' }}{{ doc.favorite ? '⭐ ' : '' }}{{ doc.title }}
            </div>
            <div class="text-[11px] ink-text-3">{{ formatRelative(doc.updatedAt) }}</div>
          </div>
        </div>
      </div>
    </div>

    <!-- 右:编辑区 -->
    <div class="flex-1 min-w-0 flex flex-col min-h-0">
      <template v-if="store.currentDoc">
        <!-- 编辑器工具栏 -->
        <div class="flex items-center gap-2 px-4 py-2.5 border-b flex-wrap" :style="{ borderColor: 'var(--ink-border)' }">
          <el-tooltip content="收藏">
            <el-button size="small" :type="store.currentDoc.favorite ? 'warning' : 'default'" :icon="Star" circle @click="toggleFavorite" />
          </el-tooltip>
          <el-tooltip content="置顶">
            <el-button size="small" :type="store.currentDoc.pinned ? 'primary' : 'default'" :icon="TopRight" circle @click="togglePinned" />
          </el-tooltip>
          <TagPicker :selected="store.currentDoc.tags" @change="changeTags" >
            <el-button size="small">
              标签{{ store.currentDoc.tags.length ? `(${store.currentDoc.tags.length})` : '' }}
            </el-button>
          </TagPicker>
          <el-button size="small" :icon="Paperclip" @click="importAttachment">插入资源</el-button>
          <el-button size="small" :icon="RefreshRight" @click="showVersions">历史</el-button>
          <el-button size="small" type="danger" plain @click="deleteCurrentDoc">删除</el-button>

          <div class="ml-auto flex items-center gap-3">
            <span class="text-xs ink-text-3">{{ saveStateText() }} · {{ wordCount() }} 字</span>
            <el-switch v-model="state.showPreview" size="small" active-text="预览" />
          </div>
        </div>

        <!-- 标题 -->
        <input
          ref="titleInputRef"
          v-model="state.editTitle"
          class="doc-title-input"
          placeholder="文档标题…"
          @input="scheduleSave"
          @keydown.enter="($event.target as HTMLInputElement).blur()"
        />

        <!-- 编辑器 + 预览 -->
        <div class="flex-1 min-h-0">
          <MarkdownEditor
            v-model="state.editContent"
            :font-size="appStore.settings?.editorFontSize"
            :show-preview="state.showPreview"
            @change="scheduleSave"
          />
        </div>

        <!-- 关联面板 -->
        <div class="flex items-center gap-5 px-4 py-2 border-t text-xs" :style="{ borderColor: 'var(--ink-border)' }">
          <span class="ink-text-3">
            链接:
            <template v-if="store.currentDoc.outgoingLinks.length === 0">无</template>
            <a v-for="link in store.currentDoc.outgoingLinks" :key="link.id" class="wiki-chip" @click="openWikiLink(link.title)">{{ link.title }}</a>
          </span>
          <span class="ink-text-3">
            反链:
            <template v-if="store.currentDoc.backlinks.length === 0">无</template>
            <a v-for="link in store.currentDoc.backlinks" :key="link.id" class="wiki-chip" @click="store.openDoc(link.id); syncEditBuffers()">{{ link.title }}</a>
          </span>
        </div>
      </template>

      <div v-else class="flex-1 flex items-center justify-center">
        <el-empty v-if="!store.docLoading" description="选择或新建一篇文档开始编辑" :image-size="110" />
        <span v-else class="ink-spinner" />
      </div>
    </div>

    <!-- 版本历史弹窗 -->
    <el-dialog v-model="state.versionsVisible" title="历史版本" width="640px">
      <el-empty v-if="state.versions.length === 0" description="还没有历史版本(编辑时每 10 分钟自动快照)" />
      <div v-for="version in state.versions" :key="version.id" class="version-row">
        <div class="min-w-0 flex-1">
          <div class="text-[13px] font-medium truncate">{{ version.title }}</div>
          <div class="text-xs ink-text-3">{{ formatFull(version.createdAt) }} · {{ version.content.length }} 字</div>
        </div>
        <el-button size="small" @click="restoreVersion(version)">恢复</el-button>
      </div>
    </el-dialog>
  </div>
</template>

<style scoped>
.folder-row {
  padding: 5px 10px;
  border-radius: 7px;
  font-size: 13px;
  cursor: pointer;
  color: var(--ink-text-2);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.folder-row:hover {
  background: var(--el-fill-color-light);
}

.folder-row-active {
  background: color-mix(in srgb, var(--ink-accent) 12%, transparent);
  color: var(--ink-accent);
}

.folder-more {
  cursor: pointer;
  padding: 0 6px;
  visibility: hidden;
}

.group:hover .folder-more {
  visibility: visible;
}

.doc-row {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 10px;
  border-radius: 8px;
  cursor: pointer;
  margin-bottom: 2px;
}

.doc-row:hover {
  background: var(--el-fill-color-light);
}

.doc-row-active {
  background: color-mix(in srgb, var(--ink-accent) 10%, transparent);
}

.doc-title-input {
  border: none;
  outline: none;
  background: transparent;
  font-size: 22px;
  font-weight: 700;
  color: var(--ink-text-1);
  padding: 14px 20px 0;
  width: 100%;
}

.wiki-chip {
  color: var(--ink-accent);
  cursor: pointer;
  margin-left: 6px;
  white-space: nowrap;
}

.wiki-chip:hover {
  text-decoration: underline;
}

.version-row {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 6px;
  border-bottom: 1px solid var(--ink-border);
}

.version-row:last-child {
  border-bottom: none;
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
