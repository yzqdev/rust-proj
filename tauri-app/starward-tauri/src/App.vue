<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import TitleBar from '@/components/TitleBar.vue'
import NavRail from '@/components/NavRail.vue'
import GameStrip from '@/components/GameStrip.vue'
import { useAppStore } from '@/stores/app'

const app = useAppStore()
const route = useRoute()
const dim = computed(() => route.meta.nav !== 'launcher')
</script>

<template>
  <div class="app-shell">
    <div class="app-background"></div>
    <TitleBar />
    <NavRail />
    <GameStrip />
    <main class="page-area" :class="{ 'page-area--dim': dim }">
      <div class="page-scroll">
        <RouterView />
      </div>
    </main>
    <div v-if="app.loading" class="loading-toast">正在加载 Starward 数据…</div>
    <div v-if="app.error" class="error-toast">数据加载失败：{{ app.error }}</div>
  </div>
</template>

<style scoped lang="scss">
.loading-toast,
.error-toast {
  position: absolute;
  right: 24px;
  bottom: 24px;
  z-index: 60;
  padding: 10px 16px;
  border-radius: 10px;
  background: rgba(10, 15, 13, 0.84);
  border: 1px solid rgba(255, 255, 255, 0.12);
}

.error-toast {
  color: #ffb4a8;
}
</style>
