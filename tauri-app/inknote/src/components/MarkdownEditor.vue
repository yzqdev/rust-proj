<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, shallowRef, watch } from 'vue'
import { ElMessage } from 'element-plus'
import { EditorState } from '@codemirror/state'
import type { Extension } from '@codemirror/state'
import { EditorView, keymap, lineNumbers } from '@codemirror/view'
import { defaultKeymap, history, historyKeymap } from '@codemirror/commands'
import { indentUnit } from '@codemirror/language'
import { markdown, markdownLanguage } from '@codemirror/lang-markdown'
import { oneDark } from '@codemirror/theme-one-dark'
import { api, emitAction } from '../api'
import { renderMarkdown, RESOURCE_URL_PREFIX } from '../utils/markdown'
import { useAppStore } from '../stores/appStore'

const props = defineProps<{
  modelValue: string
  fontSize?: number
  showPreview?: boolean
}>()

const emit = defineEmits<{
  (e: 'update:modelValue', value: string): void
  (e: 'change'): void
}>()

const appStore = useAppStore()
const containerRef = ref<HTMLDivElement | null>(null)
const view = shallowRef<EditorView | null>(null)
const dark = computed(() => appStore.resolvedTheme === 'dark')

function buildExtensions(): readonly Extension[] {
  const updateListener = EditorView.updateListener.of((update) => {
    if (update.docChanged) {
      emit('update:modelValue', update.state.doc.toString())
      emit('change')
    }
  })
  return [
    lineNumbers(),
    history(),
    keymap.of([...defaultKeymap, ...historyKeymap]),
    indentUnit.of('    '),
    markdown({ base: markdownLanguage }),
    EditorView.lineWrapping,
    EditorView.theme({ '&': { fontSize: `${props.fontSize ?? 14}px` } }),
    dark.value ? oneDark : EditorView.theme({}),
    updateListener
  ]
}

function createEditor(): EditorView {
  const editor = new EditorView({
    state: EditorState.create({ doc: props.modelValue, extensions: buildExtensions() }),
    parent: containerRef.value!
  })
  const dom = editor.dom
  dom.addEventListener('paste', onPaste)
  dom.addEventListener('drop', onDrop)
  dom.addEventListener('dragover', (event: DragEvent) => event.preventDefault())
  return editor
}

function destroyEditor(): void {
  const editor = view.value
  if (!editor) return
  editor.dom.removeEventListener('paste', onPaste)
  editor.dom.removeEventListener('drop', onDrop)
  editor.destroy()
  view.value = null
}

function recreate(): void {
  destroyEditor()
  view.value = createEditor()
}

onMounted(() => {
  view.value = createEditor()
})

onBeforeUnmount(() => {
  destroyEditor()
})

// 外部切换文档时替换内容;编辑器内部输入不回写
watch(
  () => props.modelValue,
  (value) => {
    const editor = view.value
    if (!editor) return
    const doc = editor.state.doc.toString()
    if (doc !== value) {
      editor.dispatch({ changes: { from: 0, to: doc.length, insert: value } })
    }
  }
)

// 主题 / 字号变化重建(CodeMirror 主题热切换最可靠的方式)
watch(dark, () => recreate())
watch(
  () => props.fontSize,
  () => recreate()
)

// ---------- 粘贴/拖放图片 → 资源库 ----------

async function saveFile(name: string, blob: Blob): Promise<number | null> {
  try {
    const bytes = new Uint8Array(await blob.arrayBuffer())
    const resource = await api.resources.saveBytes(name, blob.type || 'application/octet-stream', bytes)
    return resource.id
  } catch (error) {
    ElMessage.error(`保存文件失败: ${error instanceof Error ? error.message : String(error)}`)
    return null
  }
}

function insertAtCursor(text: string): void {
  const editor = view.value
  if (!editor) return
  const pos = editor.state.selection.main.head
  editor.dispatch({ changes: { from: pos, insert: text }, selection: { anchor: pos + text.length } })
  editor.focus()
}

async function onPaste(event: ClipboardEvent): Promise<void> {
  const items = event.clipboardData?.items
  if (!items) return
  for (const item of items) {
    if (item.type.startsWith('image/')) {
      event.preventDefault()
      const blob = item.getAsFile()
      if (!blob) continue
      const ext = (item.type.split('/')[1] ?? 'png').replace('jpeg', 'jpg')
      const id = await saveFile(`paste-${Date.now()}.${ext}`, blob)
      if (id !== null) insertAtCursor(`![image](${RESOURCE_URL_PREFIX}${id})`)
      return
    }
  }
}

async function onDrop(event: DragEvent): Promise<void> {
  const files = event.dataTransfer?.files
  if (!files || files.length === 0) return
  const droppable = [...files].filter((f) => /\.(png|jpe?g|gif|webp|svg|bmp|pdf|txt|md)$/i.test(f.name))
  if (droppable.length === 0) return
  event.preventDefault()
  for (const file of droppable) {
    const id = await saveFile(file.name, file)
    if (id === null) continue
    const isImage = /\.(png|jpe?g|gif|webp|svg|bmp)$/i.test(file.name)
    insertAtCursor(isImage ? `![${file.name}](${RESOURCE_URL_PREFIX}${id})` : `[附件:${file.name}](${RESOURCE_URL_PREFIX}${id})`)
  }
}

// ---------- 预览:双链跳转 ----------

const previewHtml = computed(() => renderMarkdown(props.modelValue))

function onPreviewClick(event: MouseEvent): void {
  const target = event.target as HTMLElement
  const link = target.closest('.wikilink') as HTMLElement | null
  if (link) {
    emitAction('open-wikilink', link.getAttribute('data-title'))
  }
}
</script>

<template>
  <div class="editor-root flex h-full min-h-0">
    <div ref="containerRef" class="flex-1 min-w-0 h-full overflow-hidden" />
    <div
      v-if="showPreview"
      class="md-preview w-1/2 flex-shrink-0 h-full overflow-auto border-l px-6 py-4"
      :style="{ borderColor: 'var(--ink-border)' }"
      @click="onPreviewClick"
      v-html="previewHtml"
    />
  </div>
</template>

<style scoped>
.editor-root {
  background: var(--ink-surface);
}
</style>
