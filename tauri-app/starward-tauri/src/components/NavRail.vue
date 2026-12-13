<script setup lang="ts">
import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useAppStore } from '@/stores/app'
import { isNavVisible } from '@/router'

const app = useAppStore()
const route = useRoute()
const router = useRouter()

const items = [
  { key: 'launcher', glyph: '\uE80F', label: '启动器', path: '/launcher' },
  { key: 'gameSettings', glyph: '\uE7FC', label: '游戏设置', path: '/game-settings' },
  { key: 'screenshot', glyph: '\uE91B', label: '截图', path: '/screenshots' },
  { key: 'gacha', glyph: '\uF4A5', label: '抽卡记录', path: '/gacha' },
  { key: 'records', glyph: '\uF133', label: '游戏记录', path: '/records' },
  { key: 'selfQuery', glyph: '\uE8C7', label: '自查询', path: '/self-query' },
  { key: 'beyondGacha', glyph: '\uE776', label: '幻想抽卡', path: '/beyond-gacha' },
]

const currentNav = computed(() => route.meta.nav as string | null)
const capabilities = computed(() => app.currentGame().capabilities)
const visibleItems = computed(() =>
  items.filter((item) => isNavVisible(capabilities.value, item.key)),
)
</script>

<template>
  <nav class="nav-rail" aria-label="主导航">
    <button class="nav-rail__brand" title="Starward" @click="router.push('/launcher')">&#xE8D8;</button>
    <button
      v-for="item in visibleItems"
      :key="item.key"
      class="nav-item"
      :class="{ active: currentNav === item.key }"
      :title="item.label"
      @click="router.push(item.path)"
    >
      {{ item.glyph }}
    </button>
    <div class="nav-rail__spacer"></div>
    <button
      class="nav-rail__footer"
      :class="{ active: currentNav === 'settings' }"
      title="设置"
      @click="router.push('/settings/about')"
    >
      
    </button>  </nav>
</template>
