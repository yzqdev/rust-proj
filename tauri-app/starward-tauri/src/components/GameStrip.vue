<script setup lang="ts">
import { useAppStore } from '@/stores/app'
import genshinIcon from '@/assets/games/genshin.jpg'
import starrailIcon from '@/assets/games/starrail.jpg'
import zzzIcon from '@/assets/games/zzz.jpg'
import honkai3Icon from '@/assets/games/honkai3.jpg'

const app = useAppStore()

const iconFor = (id: string) =>
  ({
    hk4e_cn: genshinIcon,
    hkrpg_cn: starrailIcon,
    nap_cn: zzzIcon,
    bh3_cn: honkai3Icon,
  })[id] ?? genshinIcon
</script>

<template>
  <div class="game-strip">
    <button
      v-for="game in app.games"
      :key="game.id"
      class="game-avatar"
      :class="{ active: game.id === app.currentGameId }"
      :title="game.displayName"
      @click="app.selectGame(game.id)"
    >
      <img :src="iconFor(game.id)" :alt="game.displayName" />
    </button>
    <button class="game-avatar" title="添加/管理游戏" @click="$router.push('/settings/download')">＋</button>
  </div>
</template>

<style scoped lang="scss">
.game-avatar img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}
</style>
