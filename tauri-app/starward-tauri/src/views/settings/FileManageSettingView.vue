<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { api, type DataPaths } from '@/types/ipc'

const paths = ref<DataPaths | null>(null)
const message = ref('读取独立数据目录…')

async function refresh() {
  try {
    paths.value = await api.getDataPaths()
    message.value = '新项目使用独立目录，不会覆盖原版 Starward 数据'
  } catch (e) {
    message.value = `读取失败：${String(e)}`
  }
}

async function backup() {
  try {
    const target = await api.backupDatabase()
    message.value = `数据库备份完成：${target}`
  } catch (e) {
    message.value = `备份失败：${String(e)}`
  }
}

onMounted(refresh)
</script>

<template>
  <div class="glass-panel file-manage">
    <h3>文件管理</h3>
    <p class="muted">{{ message }}</p>
    <div v-if="paths" class="paths">
      <div><span>数据目录</span><code>{{ paths.dataDir }}</code></div>
      <div><span>数据库</span><code>{{ paths.database }}</code></div>
      <div><span>截图目录</span><code>{{ paths.screenshotDir }}</code></div>
    </div>
    <div class="actions">
      <button class="secondary-button" @click="refresh">刷新</button>
      <button class="primary-button" @click="backup">备份数据库</button>
    </div>
    <p class="muted note">删除数据、更改用户目录、清理缓存等危险操作保留入口，后续增加二次确认与路径白名单。</p>
  </div>
</template>

<style scoped lang="scss">
.file-manage { padding: 18px; }
.paths { display: grid; gap: 10px; margin: 16px 0; div { display: grid; gap: 3px; } code { color: var(--accent-strong); word-break: break-all; } }
.actions { display: flex; gap: 8px; }
.note { margin-top: 14px; font-size: 12px; }
</style>
