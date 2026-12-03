<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { ElMessage, ElMessageBox } from 'element-plus'
import AppSidebar from './components/AppSidebar.vue'
import GlobalSearchDialog from './components/GlobalSearchDialog.vue'
import { useAppStore } from './stores/appStore'
import { api, emitAction } from './api'

const appStore = useAppStore()
const router = useRouter()
const searchVisible = ref(false)

// Ctrl/Cmd+K 全局搜索
function onKeydown(event: KeyboardEvent): void {
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
    event.preventDefault()
    searchVisible.value = true
  }
}

onMounted(async () => {
  document.addEventListener('keydown', onKeydown)
  await appStore.init()

  api.onMenuAction((action) => {
    switch (action) {
      case 'new-doc':
        void router.push('/library')
        setTimeout(() => emitAction('new-doc'), 80)
        break
      case 'new-task':
        void router.push('/tasks')
        setTimeout(() => emitAction('new-task'), 80)
        break
      case 'search':
        searchVisible.value = true
        break
      case 'settings':
        void router.push('/settings')
        break
      case 'about':
        void ElMessageBox.alert(
          `InkNote v${appStore.versions?.app ?? ''}\nTauri ${appStore.versions?.tauri ?? ''} · WebView ${appStore.versions?.webview ?? ''} · Rust ${appStore.versions?.rust ?? ''}`,
          '关于 InkNote'
        )
        break
      case 'export':
        void handleExport()
        break
      case 'import':
        void handleImport()
        break
    }
  })
})

async function handleExport(): Promise<void> {
  try {
    const result = await api.data.exportJSON()
    if (!result.filePath) {
      ElMessage.info('已取消导出')
      return
    }
    ElMessage.success(`数据已导出到 ${result.filePath}`)
  } catch (error) {
    ElMessage.error(`导出失败: ${error instanceof Error ? error.message : String(error)}`)
  }
}

async function handleImport(): Promise<void> {
  try {
    const result = await api.data.importJSON()
    if (!result) {
      ElMessage.info('已取消导入')
      return
    }
    ElMessage.success(`导入完成:${result.docs} 篇文档、${result.tasks} 个任务${result.skipped ? `,跳过 ${result.skipped} 条无效记录` : ''}`)
    emitAction('data-changed')
  } catch (error) {
    ElMessage.error(`导入失败: ${error instanceof Error ? error.message : String(error)}`)
  }
}
</script>

<template>
  <div class="flex h-screen">
    <AppSidebar />
    <main class="flex-1 min-w-0 overflow-hidden">
      <router-view />
    </main>
    <GlobalSearchDialog v-model="searchVisible" />
  </div>
</template>
