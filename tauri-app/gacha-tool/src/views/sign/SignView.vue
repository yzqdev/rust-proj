<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { invoke } from '../../services/api'
import { useAppStore } from '../../stores/app'
import { ElMessage } from 'element-plus'
import { Calendar } from '@element-plus/icons-vue'

const appStore = useAppStore()

const token = ref('')
const saving = ref(false)
const signing = ref(false)
const result = ref<{ success: boolean; message: string; roleName: string; encourageMsg: string; generalMsg: string; alreadyDone: boolean } | null>(null)

onMounted(async () => {
  const cfg = await invoke('config:get')
  token.value = (cfg as unknown as { Config_KuroToken?: string }).Config_KuroToken ?? ''
})

async function saveToken(): Promise<void> {
  saving.value = true
  try {
    await invoke('config:set', { key: 'Config_KuroToken', value: token.value.trim() })
    ElMessage.success('token 已保存')
  } finally {
    saving.value = false
  }
}

async function signIn(): Promise<void> {
  signing.value = true
  try {
    await invoke('config:set', { key: 'Config_KuroToken', value: token.value.trim() })
    result.value = await invoke('kuro:signIn')
  } catch (e) {
    ElMessage.error(String(e))
  } finally {
    signing.value = false
  }
}
</script>

<template>
  <div class="mx-auto max-w-[720px] space-y-5">
    <div class="app-card p-6">
      <div class="flex items-center gap-3">
        <el-icon :size="22" color="var(--el-color-primary)"><Calendar /></el-icon>
        <h1 class="text-lg font-bold">库街区每日签到</h1>
      </div>
      <p class="mt-2 text-sm text-[var(--app-muted)]">
        使用库街区 App 的用户 token 自动完成社区签到与通用签到。token 仅保存在本机配置文件中。
      </p>
    </div>

    <div class="app-card p-6">
      <h2 class="mb-3 text-base font-semibold">Token</h2>
      <el-input
        v-model="token"
        placeholder="粘贴库街区 token"
        clearable
        show-password
      />
      <div class="mt-3 flex items-center gap-3">
        <el-button :loading="saving" @click="saveToken">保存 Token</el-button>
        <span class="text-xs text-[var(--app-muted)]">获取方式：库街区 App → 我的 → 设置 → 关于（抓包 token 字段）</span>
      </div>
    </div>

    <div class="app-card p-6">
      <h2 class="mb-3 text-base font-semibold">签到</h2>
      <el-button type="primary" size="large" :loading="signing" @click="signIn">
        {{ signing ? '签到中…' : '立即签到' }}
      </el-button>

      <div v-if="result" class="mt-4 rounded-lg border p-4 text-sm" :class="result.success ? 'border-[var(--el-color-success)] bg-[color-mix(in_srgb,var(--el-color-success)_8%,transparent)]' : 'border-[var(--el-color-danger)] bg-[color-mix(in_srgb,var(--el-color-danger)_8%,transparent)]'">
        <div class="font-semibold" :class="result.success ? 'text-[var(--el-color-success)]' : 'text-[var(--el-color-danger)]'">
          {{ result.success ? (result.alreadyDone ? '今日已签到' : '签到成功') : '签到失败' }}
        </div>
        <div class="mt-1 text-[var(--app-text)]">{{ result.message }}</div>
        <div v-if="result.roleName" class="mt-2 text-[var(--app-muted)]">角色：{{ result.roleName }}</div>
        <div v-if="result.encourageMsg" class="mt-1 text-[var(--app-muted)]">社区签到：{{ result.encourageMsg }}</div>
        <div v-if="result.generalMsg" class="mt-1 text-[var(--app-muted)]">通用签到：{{ result.generalMsg }}</div>
      </div>
    </div>
  </div>
</template>
