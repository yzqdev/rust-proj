import { computed, reactive, toRefs } from 'vue'
import { defineStore } from 'pinia'
import { ElMessage } from 'element-plus'
import { api } from '../api'
import type { DocDetail, DocSummary, Folder, Space, TagInfo } from '../shared/types'

interface LibraryState {
  spaces: Space[]
  currentSpaceId: number
  folders: Folder[]
  docs: DocSummary[]
  docsLoading: boolean
  currentDoc: DocDetail | null
  docLoading: boolean
  saving: boolean
  savedAt: number
  search: string
  onlyFavorite: boolean
  tags: TagInfo[]
}

export const useLibraryStore = defineStore('library', () => {
  const state = reactive<LibraryState>({
    spaces: [],
    currentSpaceId: 0,
    folders: [],
    docs: [],
    docsLoading: false,
    currentDoc: null,
    docLoading: false,
    saving: false,
    savedAt: 0,
    search: '',
    onlyFavorite: false,
    tags: []
  })

  const currentSpace = computed(() => state.spaces.find((s) => s.id === state.currentSpaceId) ?? null)

  async function loadSpaces(): Promise<void> {
    try {
      state.spaces = await api.spaces.list()
      if (state.currentSpaceId === 0 && state.spaces.length > 0) {
        state.currentSpaceId = state.spaces[0]!.id
      }
      await loadFolders()
    } catch (error) {
      ElMessage.error(`加载知识库失败: ${error instanceof Error ? error.message : String(error)}`)
    }
  }

  async function selectSpace(id: number): Promise<void> {
    if (state.currentSpaceId === id) return
    state.currentSpaceId = id
    state.currentDoc = null
    await loadFolders()
    await loadDocs()
  }

  async function loadFolders(): Promise<void> {
    if (!state.currentSpaceId) return
    try {
      state.folders = await api.folders.tree(state.currentSpaceId)
    } catch (error) {
      ElMessage.error(`加载目录失败: ${error instanceof Error ? error.message : String(error)}`)
    }
  }

  async function loadDocs(): Promise<void> {
    state.docsLoading = true
    try {
      state.docs = await api.docs.list({
        spaceId: state.currentSpaceId,
        favorite: state.onlyFavorite || undefined,
        search: state.search || undefined
      })
    } catch (error) {
      ElMessage.error(`加载文档失败: ${error instanceof Error ? error.message : String(error)}`)
    } finally {
      state.docsLoading = false
    }
  }

  async function loadTags(): Promise<void> {
    try {
      state.tags = await api.tags.list()
    } catch (error) {
      ElMessage.error(`加载标签失败: ${error instanceof Error ? error.message : String(error)}`)
    }
  }

  async function openDoc(id: number): Promise<void> {
    state.docLoading = true
    try {
      state.currentDoc = await api.docs.get(id)
    } catch (error) {
      ElMessage.error(`打开文档失败: ${error instanceof Error ? error.message : String(error)}`)
    } finally {
      state.docLoading = false
    }
  }

  async function createDoc(folderId: number | null, title?: string): Promise<DocSummary | null> {
    try {
      const doc = await api.docs.create(state.currentSpaceId, folderId, title)
      await loadDocs()
      await openDoc(doc.id)
      return doc
    } catch (error) {
      ElMessage.error(`新建文档失败: ${error instanceof Error ? error.message : String(error)}`)
      return null
    }
  }

  async function saveDoc(id: number, title: string, content: string): Promise<void> {
    state.saving = true
    try {
      const result = await api.docs.save(id, { title, content })
      state.savedAt = Date.now()
      if (state.currentDoc?.id === id) {
        state.currentDoc.content = result.doc.content
        state.currentDoc.updatedAt = result.doc.updatedAt
        state.currentDoc.outgoingLinks = result.addedLinks
      }
      const index = state.docs.findIndex((d) => d.id === id)
      if (index >= 0) {
        state.docs[index]!.title = result.doc.title
        state.docs[index]!.updatedAt = result.doc.updatedAt
      }
    } catch (error) {
      ElMessage.error(`保存失败: ${error instanceof Error ? error.message : String(error)}`)
    } finally {
      state.saving = false
    }
  }

  async function deleteDoc(id: number): Promise<void> {
    try {
      await api.docs.remove(id)
      if (state.currentDoc?.id === id) state.currentDoc = null
      ElMessage.success('文档已删除')
      await loadDocs()
    } catch (error) {
      ElMessage.error(`删除失败: ${error instanceof Error ? error.message : String(error)}`)
    }
  }

  async function toggleFavorite(doc: DocSummary): Promise<void> {
    const next = !doc.favorite
    await api.docs.setFavorite(doc.id, next)
    doc.favorite = next
    if (state.currentDoc?.id === doc.id) state.currentDoc.favorite = next
  }

  async function togglePinned(doc: DocSummary): Promise<void> {
    const next = !doc.pinned
    await api.docs.setPinned(doc.id, next)
    doc.pinned = next
    if (state.currentDoc?.id === doc.id) state.currentDoc.pinned = next
    await loadDocs()
  }

  async function moveDoc(id: number, folderId: number | null): Promise<void> {
    await api.docs.move(id, folderId)
    await loadDocs()
  }

  async function setDocTags(docId: number, tagIds: number[]): Promise<void> {
    const tags = await api.docs.setTags(docId, tagIds)
    if (state.currentDoc?.id === docId) state.currentDoc.tags = tags
    const index = state.docs.findIndex((d) => d.id === docId)
    if (index >= 0 && state.docs[index]) state.docs[index].tags = tags
  }

  return { ...toRefs(state), currentSpace, loadSpaces, selectSpace, loadFolders, loadDocs, loadTags, openDoc, createDoc, saveDoc, deleteDoc, toggleFavorite, togglePinned, moveDoc, setDocTags }
})
