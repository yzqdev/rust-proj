<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { invoke } from '../../services/api'
import { useAppStore } from '../../stores/app'

const steps = ['欢迎', '配置方式', '主题', '下载渠道', '运行环境', '完成']
const active = ref(0)
const busy = ref(false)
const error = ref('')
const fontInstalled = ref(false)
const appStore = useAppStore()
const router = useRouter()

onMounted(async () => {
  fontInstalled.value = await window.api.debug.fontStatus()
})

async function run(task: () => Promise<void>): Promise<void> {
  busy.value = true
  error.value = ''
  try { await task() } catch (e) { error.value = e instanceof Error ? e.message : String(e) }
  finally { busy.value = false }
}

async function restoreBackup(): Promise<void> {
  await run(async () => {
    const file = await invoke('fs:openFile', {
      title: '选择 GachaTool 备份文件',
      filters: [{ name: 'GachaTool 备份', extensions: ['zip', 'GachaToolBackup'] }],
    })
    if (!file) return
    await window.api.debug.restoreData(file)
    await appStore.refreshConfig()
  })
}

async function chooseTheme(theme: number): Promise<void> {
  await run(() => appStore.setTheme(theme))
}

async function chooseChannel(service: number): Promise<void> {
  await run(() => appStore.setConfig('Config_UpdateService', String(service)))
}

async function openFontSettings(): Promise<void> {
  await window.api.debug.openFontSettings()
}

async function finish(): Promise<void> {
  await run(async () => {
    await appStore.setConfigMany({ Config_FirstRun: '0', Config_FirstRunStatus: '6' })
    await router.replace('/home')
  })
}
</script>

<template>
  <div class="flex h-full items-center justify-center bg-[var(--app-bg)] p-8">
    <div class="app-card w-full max-w-[760px] p-8">
      <div class="mb-8 flex items-center gap-3">
        <span class="brand-mark h-9 w-9 rounded-xl text-[11px]">GW</span>
        <div>
          <h1 class="text-xl font-bold">欢迎使用 GachaTool</h1>
          <p class="text-xs text-[var(--app-muted)]">鸣潮抽卡记录管理与统计分析工具</p>
        </div>
      </div>

      <el-steps :active="active" finish-status="success" simple class="mb-8">
        <el-step v-for="step in steps" :key="step" :title="step" />
      </el-steps>

      <div class="min-h-[220px]">
        <div v-if="active === 0" class="text-center">
          <div class="text-3xl font-semibold">很高兴见到你</div>
          <p class="mt-3 text-sm text-[var(--app-muted)]">接下来会用几个简单步骤完成初始化。</p>
        </div>

        <div v-else-if="active === 1" class="space-y-4">
          <h2 class="text-base font-semibold">选择配置方式</h2>
          <div class="grid grid-cols-2 gap-4">
            <button class="stat-card text-left" @click="active = 2">
              <div class="text-sm font-semibold">创建全新配置</div>
              <div class="mt-1 text-xs text-[var(--app-muted)]">使用默认设置开始</div>
            </button>
            <button class="stat-card text-left" :disabled="busy" @click="restoreBackup">
              <div class="text-sm font-semibold">恢复已有备份</div>
              <div class="mt-1 text-xs text-[var(--app-muted)]">从备份 zip 还原</div>
            </button>
          </div>
        </div>

        <div v-else-if="active === 2" class="space-y-4">
          <h2 class="text-base font-semibold">选择主题</h2>
          <div class="grid grid-cols-3 gap-4">
            <button v-for="item in [{ label: '跟随系统', value: 0 }, { label: '浅色', value: 1 }, { label: '深色', value: 2 }]" :key="item.value"
              class="stat-card text-center" :disabled="busy" @click="chooseTheme(item.value)">
              <div class="text-sm font-semibold">{{ item.label }}</div>
            </button>
          </div>
        </div>

        <div v-else-if="active === 3" class="space-y-4">
          <h2 class="text-base font-semibold">选择资源下载渠道</h2>
          <div class="grid grid-cols-2 gap-4">
            <button class="stat-card text-left" :disabled="busy" @click="chooseChannel(2)">
              <div class="text-sm font-semibold">JSG-DS</div>
              <div class="mt-1 text-xs text-[var(--app-muted)]">默认下载节点</div>
            </button>
            <button class="stat-card text-left" :disabled="busy" @click="chooseChannel(0)">
              <div class="text-sm font-semibold">GitHub</div>
              <div class="mt-1 text-xs text-[var(--app-muted)]">使用 GitHub Releases</div>
            </button>
          </div>
        </div>

        <div v-else-if="active === 4" class="space-y-4">
          <h2 class="text-base font-semibold">检查运行环境</h2>
          <div class="rounded-lg bg-[var(--app-bg)] p-4 text-sm">
            <div>图标字体：{{ fontInstalled ? '已安装' : '未检测到' }}</div>
            <div class="mt-1">数据目录：{{ appStore.appInfo?.dataPath }}</div>
          </div>
          <el-button v-if="!fontInstalled" @click="openFontSettings">打开字体安装指引</el-button>
        </div>

        <div v-else class="text-center">
          <div class="text-3xl font-semibold">准备就绪</div>
          <p class="mt-3 text-sm text-[var(--app-muted)]">所有初始化步骤已完成。</p>
        </div>
      </div>

      <el-alert v-if="error" :title="error" type="error" show-icon class="mt-4" />

      <div class="mt-8 flex justify-end gap-3">
        <el-button v-if="active > 0 && active < 5" @click="active--">上一步</el-button>
        <el-button v-if="active < 4" type="primary" :loading="busy" @click="active++">下一步</el-button>
        <el-button v-else-if="active === 4" type="primary" @click="active = 5">完成配置</el-button>
        <el-button v-else type="primary" :loading="busy" @click="finish">进入应用</el-button>
      </div>
    </div>
  </div>
</template>
