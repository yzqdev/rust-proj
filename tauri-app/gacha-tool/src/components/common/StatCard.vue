<script setup lang="ts">
import type { Component } from 'vue'

/**
 * 通用统计卡片
 * tone 决定左侧强调条与数值颜色；value 已由调用方格式化为字符串。
 */
withDefaults(defineProps<{
  label: string
  value: string | number
  tone?: 'neutral' | 'rarity5' | 'rarity4' | 'rarity3' | 'info' | 'success' | 'danger'
  icon?: Component
  hint?: string
  ratio?: string
  /** 长文本值（如日期时间）用小字号，避免大字号换行堆叠 */
  compact?: boolean
}>(), {
  tone: 'neutral',
  compact: false,
})
</script>

<template>
  <div class="stat-card" :class="`tone-${tone}`">
    <div class="flex items-center gap-1.5 text-[var(--app-muted)]">
      <el-icon v-if="icon" class="stat-card__icon"><component :is="icon" /></el-icon>
      <span class="stat-label">{{ label }}</span>
    </div>
    <div class="mt-1" :class="compact ? 'stat-value--compact' : 'stat-value'">{{ value }}</div>
    <div v-if="hint || ratio" class="mt-1 flex items-center gap-2 text-[11px] text-[var(--app-muted)]">
      <span v-if="hint">{{ hint }}</span>
      <span v-if="ratio" class="font-medium" :class="tone === 'rarity5' ? 'text-rarity-5' : tone === 'rarity4' ? 'text-rarity-4' : 'text-accent'">
        {{ ratio }}
      </span>
    </div>
  </div>
</template>

<style scoped>
.stat-card__icon {
  font-size: 14px;
}
.stat-value--compact {
  font-size: 14px;
  font-weight: 700;
  line-height: 1.35;
  font-variant-numeric: tabular-nums;
  word-break: break-all;
}
</style>
