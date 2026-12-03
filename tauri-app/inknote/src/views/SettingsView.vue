<script setup lang="ts">
import { onBeforeUnmount, onMounted, reactive, toRefs } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { useAppStore } from '../stores/appStore'
import { api } from '../api'
import { formatSize, formatFull } from '../utils/format'
import type { BackupInfo, StorageStats, ThemeMode } from '../shared/types'

const appStore = useAppStore()

const state = reactive({
  backups: [] as BackupInfo[],
  stats: null as StorageStats | null,
  busy: '' as string,
  autoBackupTimer: 0
})

const { backups, stats, busy } = toRefs(state)

const THEME_OPTIONS: Array<{ value: ThemeMode; label: string }> = [
  { value: 'light', label: '浅色' },
  { value: 'dark', label: '深色' },
  { value: 'system', label: '跟随系统' }
]

onMounted(() => {
  void loadBackupData()
  scheduleAutoBackup()
  void api.app.setZoomFactor(document.documentElement.dataset.zoomFactor ? Number(document.documentElement.dataset.zoomFactor) : 1)
})

onBeforeUnmount(() => {
  window.clearInterval(state.autoBackupTimer)
})

// 自动备份:每小时检查一次(设置开启时)
function scheduleAutoBackup(): void {
  state.autoBackupTimer = window.setInterval(async () => {
    const settings = appStore.settings
    if (!settings?.autoBackup) return
    try {
      const list = await api.backup.list()
      const latest = list[0]
      // 距上次备份超过 24h 才创建
      if (!latest || Date.now() - latest.createdAt > 24 * 3600e3) {
        await api.backup.create()
        await pruneBackups()
        await loadBackupData()
      }
    } catch {
      // 静默失败,不打扰用户
    }
  }, 3600e3)
}

async function pruneBackups(): Promise<void> {
  const keep = appStore.settings?.backupKeep ?? 10
  const list = await api.backup.list()
  for (const backup of list.slice(keep)) {
    await api.backup.remove(backup.name)
  }
}

async function loadBackupData(): Promise<void> {
  try {
    state.backups = await api.backup.list()
    state.stats = await api.storage.stats()
  } catch (error) {
    ElMessage.error(`加载备份信息失败: ${error instanceof Error ? error.message : String(error)}`)
  }
}

async function changeTheme(theme: ThemeMode): Promise<void> {
  await appStore.setTheme(theme)
}

async function patch(patch: Parameters<typeof appStore.patchSettings>[0]): Promise<void> {
  await appStore.patchSettings(patch)
}

async function createBackup(): Promise<void> {
  state.busy = 'backup'
  try {
    const result = await api.backup.create()
    ElMessage.success(`备份完成:${result.name}`)
    await loadBackupData()
  } catch (error) {
    ElMessage.error(`备份失败: ${error instanceof Error ? error.message : String(error)}`)
  } finally {
    state.busy = ''
  }
}

async function restoreBackup(name: string): Promise<void> {
  try {
    await ElMessageBox.confirm('恢复此备份?应用会自动重启并覆盖当前数据。', '恢复备份', { type: 'warning', confirmButtonText: '恢复并重启' })
    await api.backup.restore(name)
  } catch {
    // 用户取消
  }
}

async function removeBackup(name: string): Promise<void> {
  try {
    await ElMessageBox.confirm(`删除备份 ${name}?`, '删除备份', { type: 'warning' })
    await api.backup.remove(name)
    await loadBackupData()
  } catch {
    // 用户取消
  }
}

async function exportJSON(): Promise<void> {
  state.busy = 'export'
  try {
    const result = await api.data.exportJSON()
    if (!result.filePath) {
      ElMessage.info('已取消导出')
      return
    }
    ElMessage.success(`数据已导出到 ${result.filePath}`)
  } catch (error) {
    ElMessage.error(`导出失败: ${error instanceof Error ? error.message : String(error)}`)
  } finally {
    state.busy = ''
  }
}

async function importJSON(): Promise<void> {
  state.busy = 'import'
  try {
    const result = await api.data.importJSON()
    if (!result) {
      ElMessage.info('已取消导入')
      return
    }
    ElMessage.success(`导入完成:${result.docs} 篇文档、${result.tasks} 个任务`)
  } catch (error) {
    ElMessage.error(`导入失败: ${error instanceof Error ? error.message : String(error)}`)
  } finally {
    state.busy = ''
  }
}

async function openDataFolder(): Promise<void> {
  await api.app.openDataFolder()
}
</script>

<template>
  <div class="h-full overflow-auto">
    <div class="max-w-[760px] mx-auto px-9 py-7">
      <h1 class="text-[20px] font-bold mb-1">设置</h1>
      <p class="text-[13px] ink-text-2 mb-6">外观、编辑器、备份与数据管理</p>

      <!-- 外观 -->
      <section class="mb-7">
        <h2 class="setting-title">外观</h2>
        <div class="ink-surface">
          <div class="setting-row">
            <div class="flex-1">
              <div class="row-title">主题</div>
              <div class="row-desc">立即生效,所有页面保持一致</div>
            </div>
            <el-radio-group :model-value="appStore.settings?.theme" @update:model-value="changeTheme($event as ThemeMode)">
              <el-radio-button v-for="option in THEME_OPTIONS" :key="option.value" :value="option.value">{{ option.label }}</el-radio-button>
            </el-radio-group>
          </div>
          <div class="setting-row">
            <div class="flex-1">
              <div class="row-title">最小化到托盘</div>
              <div class="row-desc">关闭窗口时隐藏到系统托盘,而不是退出应用</div>
            </div>
            <el-switch :model-value="appStore.settings?.minimizeToTray" @update:model-value="patch({ minimizeToTray: $event as boolean })" />
          </div>
        </div>
      </section>

      <!-- 编辑器 -->
      <section class="mb-7">
        <h2 class="setting-title">编辑器</h2>
        <div class="ink-surface">
          <div class="setting-row">
            <div class="flex-1">
              <div class="row-title">字号</div>
              <div class="row-desc">编辑器与预览的基准字号</div>
            </div>
            <el-slider
              :model-value="appStore.settings?.editorFontSize ?? 14"
              :min="12"
              :max="22"
              :step="1"
              style="width: 200px"
              @update:model-value="patch({ editorFontSize: $event as number })"
            />
          </div>
          <div class="setting-row">
            <div class="flex-1">
              <div class="row-title">自动保存间隔</div>
              <div class="row-desc">停止输入后延迟保存的时间(毫秒)</div>
            </div>
            <el-select :model-value="appStore.settings?.autosaveIntervalMs" style="width: 130px" @update:model-value="patch({ autosaveIntervalMs: $event as number })">
              <el-option label="0.5 秒" :value="500" />
              <el-option label="1.5 秒" :value="1500" />
              <el-option label="3 秒" :value="3000" />
              <el-option label="5 秒" :value="5000" />
            </el-select>
          </div>
        </div>
      </section>

      <!-- 备份 -->
      <section class="mb-7">
        <h2 class="setting-title">备份</h2>
        <div class="ink-surface">
          <div class="setting-row">
            <div class="flex-1">
              <div class="row-title">每日自动备份</div>
              <div class="row-desc">开启后每小时检查,距上次备份超过 24 小时自动创建</div>
            </div>
            <el-switch :model-value="appStore.settings?.autoBackup" @update:model-value="patch({ autoBackup: $event as boolean })" />
          </div>
          <div class="setting-row">
            <div class="flex-1">
              <div class="row-title">保留份数</div>
              <div class="row-desc">超出数量的旧备份自动清理</div>
            </div>
            <el-input-number :model-value="appStore.settings?.backupKeep ?? 10" :min="3" :max="50" size="small" @update:model-value="patch({ backupKeep: $event as number })" />
          </div>
          <div class="setting-row">
            <div class="flex-1">
              <div class="row-title">立即备份</div>
              <div class="row-desc">备份包含数据库与全部附件,保存在数据目录 backups 下</div>
            </div>
            <el-button size="small" type="primary" :loading="busy === 'backup'" @click="createBackup">备份</el-button>
          </div>
        </div>
        <div v-if="backups.length > 0" class="ink-surface mt-2.5">
          <div v-for="backup in backups" :key="backup.name" class="setting-row">
            <div class="flex-1 min-w-0">
              <div class="row-title font-mono text-[12.5px]">{{ backup.name }}</div>
              <div class="row-desc">{{ formatFull(backup.createdAt) }} · {{ formatSize(backup.size) }}</div>
            </div>
            <el-button size="small" @click="restoreBackup(backup.name)">恢复</el-button>
            <el-button size="small" type="danger" plain @click="removeBackup(backup.name)">删除</el-button>
          </div>
        </div>
      </section>

      <!-- 数据 -->
      <section class="mb-7">
        <h2 class="setting-title">数据</h2>
        <div class="ink-surface" v-if="stats">
          <div class="setting-row"><div class="row-title w-40 flex-shrink-0">数据库大小</div><div class="text-[13px]">{{ formatSize(stats.dbSize) }}</div></div>
          <div class="setting-row"><div class="row-title w-40 flex-shrink-0">附件大小</div><div class="text-[13px]">{{ formatSize(stats.attachmentsSize) }}</div></div>
          <div class="setting-row"><div class="row-title w-40 flex-shrink-0">备份占用</div><div class="text-[13px]">{{ formatSize(stats.backupsSize) }}</div></div>
          <div class="setting-row"><div class="row-title w-40 flex-shrink-0">完整性检查</div><div class="text-[13px]" :style="{ color: stats.integrity === 'ok' ? 'var(--el-color-success)' : 'var(--el-color-danger)' }">{{ stats.integrity }}</div></div>
          <div class="setting-row">
            <div class="row-title w-40 flex-shrink-0">导出 / 导入</div>
            <div class="flex gap-2">
              <el-button size="small" :loading="busy === 'export'" @click="exportJSON">导出 JSON</el-button>
              <el-button size="small" :loading="busy === 'import'" @click="importJSON">导入 JSON</el-button>
            </div>
          </div>
          <div class="setting-row">
            <div class="row-title w-40 flex-shrink-0">数据目录</div>
            <el-button size="small" @click="openDataFolder">打开文件夹</el-button>
          </div>
        </div>
      </section>

      <!-- 关于 -->
      <section class="mb-10">
        <h2 class="setting-title">关于</h2>
        <div class="ink-surface" v-if="appStore.versions">
          <div class="setting-row"><div class="row-title w-40 flex-shrink-0">应用</div><div class="text-[13px]">InkNote v{{ appStore.versions.app }}</div></div>
          <div class="setting-row"><div class="row-title w-40 flex-shrink-0">运行时</div><div class="text-[13px] font-mono text-[12px]">Tauri {{ appStore.versions.tauri }} · WebView {{ appStore.versions.webview }} · Rust {{ appStore.versions.rust }}</div></div>
        </div>
      </section>
    </div>
  </div>
</template>

<style scoped>
.setting-title {
  font-size: 12.5px;
  font-weight: 700;
  letter-spacing: 0.5px;
  text-transform: uppercase;
  color: var(--ink-text-3);
  margin-bottom: 8px;
}

.setting-row {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 13px 16px;
}

.setting-row + .setting-row {
  border-top: 1px solid var(--ink-border);
}

.row-title {
  font-size: 13.5px;
  font-weight: 600;
}

.row-desc {
  font-size: 12.5px;
  color: var(--ink-text-2);
  margin-top: 1px;
}
</style>
