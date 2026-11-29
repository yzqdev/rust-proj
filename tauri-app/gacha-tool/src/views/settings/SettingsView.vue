<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { invoke } from '../../services/api'
import { useAppStore } from '../../stores/app'

const appStore = useAppStore()
const fontInstalled = ref(false)
const paths = ref<{ config: string; database: string; root: string } | null>(null)

onMounted(async () => {
  fontInstalled.value = await window.api.debug.fontStatus()
  paths.value = await window.api.debug.paths()
})

function flag(key: string): boolean {
  return appStore.config?.[key as keyof typeof appStore.config] === '1'
}

async function toggle(key: string, value: boolean | string | number): Promise<void> {
  await appStore.setConfig(key, String(value))
  if (key === 'Config_StartOnLogin') await invoke('system:setStartOnLogin', { enabled: value === true || value === '1' })
}

async function openFontSettings(): Promise<void> {
  await window.api.debug.openFontSettings()
}

async function checkUpdate(): Promise<void> {
  try {
    const info = await invoke('updater:check')
    if (!info) { ElMessage.info('当前已是最新版本'); return }
    await ElMessageBox.confirm(`发现新版本 ${info.version}，是否下载并安装？`, '检查更新')
    const file = await invoke('updater:download', { url: info.downloadUrl })
    await invoke('updater:install', { filePath: file })
  } catch (e) {
    if (e !== 'cancel' && e !== 'close') ElMessage.error(e instanceof Error ? e.message : String(e))
  }
}

async function backup(): Promise<void> {
  await window.api.debug.backupData()
  ElMessage.success('数据备份完成')
}

async function restore(): Promise<void> {
  const file = await invoke('fs:openFile', {
    title: '选择备份文件',
    filters: [{ name: '备份', extensions: ['GachaToolBackup', 'zip'] }],
  })
  if (!file) return
  await ElMessageBox.confirm('恢复备份会覆盖当前数据（恢复前会自动另存一份），是否继续？', '确认恢复', { type: 'warning' })
  await window.api.debug.restoreData(file)
  ElMessage.success('恢复完成，请重启应用')
}

async function clearAll(): Promise<void> {
  try {
    await ElMessageBox.confirm('将清空所有应用数据，此操作不可撤销。', '危险操作', { type: 'error' })
    await window.api.debug.clearData()
    ElMessage.success('数据已清空')
  } catch { /* 用户取消 */ }
}

function testWait(): void {
  appStore.setWait({ visible: true, title: '测试等待遮罩', subtitle: '3 秒后自动关闭', percent: 35, cancellable: true })
  window.setTimeout(() => appStore.setWait({ visible: false }), 3000)
}

async function testError(): Promise<void> {
  await invoke('system:writeLog', { level: 'error', message: '这是一条测试错误日志', scope: 'debug' })
  appStore.pushNotification({ type: 'error', title: '测试错误通知', message: '调试模式下的错误通知示例' })
}
</script>

<template>
  <div class="page-container space-y-4">
    <el-tabs tab-position="left" class="app-card p-4" style="min-height: 560px">
      <el-tab-pane label="通用设置">
        <h2 class="mb-5 text-base font-semibold">通用设置</h2>
        <div class="space-y-5">
          <div class="flex items-center justify-between"><div>开启控制台</div><el-switch :model-value="flag('Config_ConsoleMode')" @change="toggle('Config_ConsoleMode', $event)" /></div>
          <div class="flex items-center justify-between"><div>Terminal 模式（需重启）</div><el-switch :model-value="flag('Config_TerminalMode')" @change="toggle('Config_TerminalMode', $event)" /></div>
          <div class="flex items-center justify-between"><div>管理员身份运行（需重启）</div><el-switch :model-value="flag('Config_AdminMode')" @change="toggle('Config_AdminMode', $event)" /></div>
          <div class="flex items-center justify-between"><div>开机启动</div><el-switch :model-value="flag('Config_StartOnLogin')" @change="toggle('Config_StartOnLogin', $event)" /></div>
          <div class="flex items-center justify-between"><div>关闭窗口时最小化到托盘</div><el-switch :model-value="flag('Config_MinimizeToTray')" @change="toggle('Config_MinimizeToTray', $event)" /></div>
        </div>
      </el-tab-pane>

      <el-tab-pane label="外观设置">
        <h2 class="mb-5 text-base font-semibold">外观设置</h2>
        <div class="space-y-5">
          <div>
            <div class="mb-2">主题</div>
            <el-radio-group :model-value="Number(appStore.config?.Config_DayNight ?? 2)" @change="appStore.setTheme(Number($event))">
              <el-radio-button :value="0">跟随系统</el-radio-button>
              <el-radio-button :value="1">浅色</el-radio-button>
              <el-radio-button :value="2">深色</el-radio-button>
            </el-radio-group>
          </div>
          <div class="flex items-center justify-between"><div>界面动画</div><el-switch :model-value="flag('Config_Animations')" @change="toggle('Config_Animations', $event)" /></div>
          <div class="flex items-center justify-between"><div>在线背景资源</div><el-switch :model-value="flag('Config_BackgroundEnabled')" @change="toggle('Config_BackgroundEnabled', $event)" /></div>
        </div>
      </el-tab-pane>

      <el-tab-pane label="数据管理">
        <h2 class="mb-5 text-base font-semibold">数据管理</h2>
        <div class="space-y-4">
          <div class="break-all rounded-lg bg-[var(--app-surface-2)] p-3 text-xs text-[var(--app-muted)]">
            <div>配置：{{ paths?.config }}</div><div class="mt-1">数据库：{{ paths?.database }}</div>
          </div>
          <div class="flex flex-wrap gap-3">
            <el-button @click="backup">备份全部数据</el-button>
            <el-button @click="restore">恢复备份</el-button>
            <el-button @click="invoke('fs:openDataDir')">打开数据目录</el-button>
            <el-button type="danger" plain @click="clearAll">清空所有数据</el-button>
          </div>
        </div>
      </el-tab-pane>

      <el-tab-pane label="资源设置">
        <h2 class="mb-5 text-base font-semibold">资源设置</h2>
        <div class="space-y-5">
          <div>
            <div class="mb-2">下载渠道</div>
            <el-radio-group :model-value="appStore.config?.Config_UpdateService" @change="toggle('Config_UpdateService', $event)">
              <el-radio-button value="2">JSG-DS</el-radio-button>
              <el-radio-button value="0">GitHub</el-radio-button>
            </el-radio-group>
          </div>
          <div class="flex items-center justify-between">
            <div>图标字体：{{ fontInstalled ? '已安装' : '未安装' }}</div>
            <el-button size="small" @click="openFontSettings">安装指引</el-button>
          </div>
          <div class="flex items-center justify-between">
            <div>缓存目录（视频 / 背景 / 更新包）</div>
            <el-button size="small" @click="invoke('fs:openPath', { target: `${appStore.appInfo?.dataPath}/VideoCache` })">打开缓存目录</el-button>
          </div>
          <div class="flex items-center justify-between">
            <div>应用更新（GitHub Releases）</div>
            <el-button size="small" type="primary" @click="checkUpdate">检查更新</el-button>
          </div>
        </div>
      </el-tab-pane>

      <el-tab-pane v-if="appStore.appInfo?.isDev" label="调试设置">
        <h2 class="mb-5 text-base font-semibold">调试设置（仅开发环境）</h2>
        <div class="flex flex-wrap gap-3">
          <el-button @click="appStore.pushNotification({ type: 'success', title: '测试通知', message: '调试通知示例' })">测试通知</el-button>
          <el-button @click="ElMessageBox.alert('这是一个测试对话框', '测试')">测试对话框</el-button>
          <el-button @click="testWait">测试等待遮罩</el-button>
          <el-button @click="testError">测试异常与日志</el-button>
          <el-button @click="invoke('system:writeLog', { level: 'info', message: '测试日志', scope: 'debug' })">测试日志</el-button>
        </div>
      </el-tab-pane>
    </el-tabs>
  </div>
</template>
