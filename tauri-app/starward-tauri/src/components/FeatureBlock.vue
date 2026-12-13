<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'

const props = defineProps<{
  title: string
  subtitle?: string
  status?: 'implemented' | 'partial' | 'placeholder' | 'unstarted'
  note?: string
}>()

const route = useRoute()
const statusLabel = computed(
  () =>
    ({
      implemented: '已实现',
      partial: '部分完成',
      placeholder: '结构化 Placeholder',
      unstarted: '待实现',
    })[props.status ?? 'placeholder'],
)
</script>

<template>
  <section class="feature-block glass-panel">
    <header class="feature-block__header">
      <div>
        <h2>{{ title }}</h2>
        <p v-if="subtitle" class="muted">{{ subtitle }}</p>
      </div>
      <span v-if="status" class="placeholder-badge">{{ statusLabel }}</span>
    </header>
    <p v-if="note" class="feature-block__note">{{ note }}</p>
    <div class="feature-block__body">
      <slot></slot>
    </div>
    <footer class="feature-block__footer muted">
      路由：{{ route.path }} · 按原版页面结构保留入口和交互
    </footer>
  </section>
</template>

<style scoped lang="scss">
.feature-block {
  padding: 20px 22px;
  margin: 20px 24px;
}

.feature-block__header {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 16px;
}

h2 {
  margin: 0 0 4px;
  font-size: 18px;
  font-weight: 600;
}

p {
  margin: 0;
}

.feature-block__note {
  margin-top: 12px;
  color: #f0c988;
  font-size: 12px;
}

.feature-block__body {
  margin-top: 16px;
}

.feature-block__footer {
  margin-top: 16px;
  padding-top: 12px;
  border-top: 1px solid rgba(255, 255, 255, 0.08);
  font-size: 11px;
}
</style>
