<script setup lang="ts">
/** 统一空状态：替代散落的 el-empty 与纯文字占位 */
withDefaults(defineProps<{
  description?: string
  icon?: string
}>(), {
  description: '暂无数据',
})
</script>

<template>
  <div class="app-card empty-state">
    <el-empty :description="description" :image-size="72">
      <slot />
    </el-empty>
  </div>
</template>

<style scoped>
.empty-state {
  padding: 32px 16px;
}
</style>
