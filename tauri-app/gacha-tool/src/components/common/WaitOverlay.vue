<script setup lang="ts">
import { invoke } from '../../services/api'
import { useAppStore } from '../../stores/app'

const appStore = useAppStore()

async function cancel(): Promise<void> {
  await invoke('gacha:cancelFetch')
}
</script>

<template>
  <transition name="page">
    <div v-if="appStore.wait.visible" class="fixed inset-0 z-[2500] flex items-center justify-center bg-black/45 backdrop-blur-sm">
      <div class="app-card w-[360px] p-7 text-center">
        <el-icon class="is-loading" size="34" color="var(--el-color-primary)"><Loading /></el-icon>
        <div class="mt-4 text-base font-semibold">{{ appStore.wait.title ?? '请稍候' }}</div>
        <div class="mt-1 text-xs text-[var(--app-muted)]">{{ appStore.wait.subtitle ?? '正在处理，请不要关闭窗口' }}</div>
        <el-progress
          v-if="appStore.wait.percent !== undefined"
          :percentage="Math.round(appStore.wait.percent)"
          class="mt-5"
          :stroke-width="8"
        />
        <el-button v-if="appStore.wait.cancellable" class="mt-5" @click="cancel">取消</el-button>
      </div>
    </div>
  </transition>
</template>
