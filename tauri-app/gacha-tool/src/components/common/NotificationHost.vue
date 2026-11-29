<script setup lang="ts">
import { useAppStore } from '../../stores/app'

const appStore = useAppStore()

const icons: Record<string, string> = {
  success: '✓', info: 'i', warning: '!', error: '×',
}
</script>

<template>
  <div class="fixed right-5 top-12 z-[3000] flex w-[380px] flex-col gap-2 pointer-events-none">
    <transition-group name="page">
      <div
        v-for="item in appStore.notifications"
        :key="item.id"
        class="pointer-events-auto rounded-xl border bg-[var(--app-surface)] p-3 shadow-lg"
        :class="{
          'border-emerald-400/60': item.type === 'success',
          'border-sky-400/60': item.type === 'info',
          'border-amber-400/60': item.type === 'warning',
          'border-red-400/60': item.type === 'error',
        }"
      >
        <div class="flex items-start gap-3">
          <span
            class="mt-0.5 flex h-6 w-6 shrink-0 items-center justify-center rounded-full text-xs font-bold text-white"
            :class="{
              'bg-emerald-500': item.type === 'success',
              'bg-sky-500': item.type === 'info',
              'bg-amber-500': item.type === 'warning',
              'bg-red-500': item.type === 'error',
            }"
          >{{ icons[item.type] ?? 'i' }}</span>
          <div class="min-w-0 flex-1">
            <div class="text-sm font-semibold">{{ item.title }}</div>
            <div class="mt-0.5 whitespace-pre-wrap break-words text-xs text-[var(--app-muted)]">{{ item.message }}</div>
            <button
              v-if="item.actionText"
              class="mt-2 text-xs text-blue-500 hover:underline"
              @click="item.actionId && appStore.pushNotification({ type: 'info', title: '操作', message: item.actionId })"
            >{{ item.actionText }}</button>
          </div>
          <button class="text-[var(--app-muted)] hover:text-[var(--app-text)]" @click="appStore.dismiss(item.id)">×</button>
        </div>
      </div>
    </transition-group>
  </div>
</template>
