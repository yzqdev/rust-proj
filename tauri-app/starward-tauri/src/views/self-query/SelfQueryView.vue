<script setup lang="ts">
import FeatureBlock from '@/components/FeatureBlock.vue'

const sections = [
  { title: '原神自查询', desc: '角色、圣遗物与背包数据', status: 'placeholder' as const },
  { title: '星铁自查询', desc: '角色、光锥与遗器数据', status: 'placeholder' as const },
  { title: '绝区零自查询', desc: '代理人、音擎与驱动盘数据', status: 'placeholder' as const },
]
</script>

<template>
  <FeatureBlock
    title="账号自查询"
    subtitle="SelfQueryPage"
    status="placeholder"
    note="原版依赖外部接口与角色数据；保留查询表单与结果区结构。"
  >
    <div class="query-form">
      <label class="field"><span>UID</span><input placeholder="输入游戏 UID" /></label>
      <label class="field"><span>查询类型</span><select><option>角色</option><option>道具</option></select></label>
      <button class="primary-button">查询</button>
    </div>
    <div class="section-grid">
      <div v-for="section in sections" :key="section.title" class="glass-panel section">
        <strong>{{ section.title }}</strong>
        <p class="muted">{{ section.desc }}</p>
        <span class="placeholder-badge">Placeholder</span>
      </div>
    </div>
  </FeatureBlock>
</template>

<style scoped lang="scss">
.query-form {
  display: grid;
  grid-template-columns: 1fr 1fr auto;
  gap: 12px;
  align-items: end;
  margin-bottom: 16px;
}
.section-grid {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 12px;
}
.section {
  padding: 16px;
}
</style>
