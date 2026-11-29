<script setup lang="ts">
import type { Component } from 'vue'

/** 内容分区卡片：统一标题栏 + 内容插槽，替代手写 app-card + h3 */
withDefaults(defineProps<{
  title: string
  icon?: Component
  subtitle?: string
}>(), {})
</script>

<template>
  <section class="app-card p-4">
    <div class="section-card__head">
      <span v-if="icon" class="section-card__icon"><el-icon><component :is="icon" /></el-icon></span>
      <h3 class="section-card__title">{{ title }}</h3>
      <span v-if="subtitle" class="section-card__subtitle">{{ subtitle }}</span>
    </div>
    <slot />
  </section>
</template>
