<script setup lang="ts">
import FeatureBlock from '@/components/FeatureBlock.vue'
</script>

<template>
  <FeatureBlock
    title="幻想抽卡 / 梦真一掷"
    subtitle="GenshinBeyondGachaPage"
    status="placeholder"
    note="原版有独立页面、记录表和信息缓存；协议未在本地源码中完整暴露，保留页面结构与操作入口。"
  >
    <div class="toolbar">
      <button class="secondary-button">更新记录</button>
      <button class="secondary-button">切换 UID</button>
      <button class="secondary-button">导出</button>
      <button class="primary-button">统计</button>
    </div>
    <div class="placeholder-content glass-panel">
      <div>记录列表（模拟）</div>
      <div class="skeleton" v-for="n in 6" :key="n"></div>
    </div>
  </FeatureBlock>
</template>

<style scoped lang="scss">
.toolbar { display: flex; gap: 8px; margin-bottom: 14px; }
.placeholder-content { padding: 16px; }
.skeleton { height: 38px; margin-top: 10px; border-radius: 8px; background: rgba(255,255,255,.07); }
</style>
