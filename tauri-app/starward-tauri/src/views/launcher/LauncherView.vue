<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { useAppStore } from '@/stores/app'
import { api } from '@/types/ipc'
import FeatureBlock from '@/components/FeatureBlock.vue'
import starwardLogo from '@/assets/logo.png'

type NoticeTab = 'events' | 'notices' | 'info'

const app = useAppStore()
const router = useRouter()
const activeTab = ref<NoticeTab>('events')
const running = ref(false)
const launching = ref(false)
const showStartSettings = ref(false)
const notice = ref<string | null>(null)

const noticesFor = (gameId: string): Record<NoticeTab, Array<{ title: string; date: string }>> => {
  if (gameId === 'hkrpg_cn') {
    return {
      events: [
        { title: 'Honkai: Star Rail Version 3.2 Preview', date: '03/14' },
        { title: 'Special Program Post Sharing Event', date: '03/14' },
      ],
      notices: [{ title: 'Version 3.2 update maintenance notice', date: '03/12' }],
      info: [{ title: 'Starward Tauri Edition migration notes', date: '03/10' }],
    }
  }
  if (gameId === 'nap_cn') {
    return {
      events: [
        { title: 'Zenless Zone Zero Version 1.7 Preview', date: '03/14' },
        { title: 'Signal Search Event', date: '03/14' },
      ],
      notices: [{ title: 'Version 1.7 update maintenance notice', date: '03/12' }],
      info: [{ title: 'Starward Tauri Edition migration notes', date: '03/10' }],
    }
  }
  if (gameId === 'bh3_cn') {
    return {
      events: [{ title: 'Honkai Impact 3rd Event Preview', date: '03/14' }],
      notices: [{ title: 'Maintenance notice', date: '03/12' }],
      info: [{ title: 'Starward Tauri Edition migration notes', date: '03/10' }],
    }
  }
  return {
    events: [
      { title: 'Genshin Impact Version 5.5 Preview', date: '03/14' },
      { title: 'Special Program Post Sharing Raffle Event', date: '03/14' },
    ],
    notices: [{ title: 'Version 5.5 update maintenance notice', date: '03/12' }],
    info: [{ title: 'Starward Tauri Edition migration notes', date: '03/10' }],
  }
}

const game = computed(() => app.currentGame())
const canLaunch = computed(() => game.value.installed)
const notices = computed(() => noticesFor(game.value.id))
const launchLabel = computed(() => (running.value ? 'Game Running' : 'Start Game'))

async function refreshRunning() {
  try {
    running.value = await api.checkGameRunning('YuanShen.exe')
  } catch {
    running.value = false
  }
}

async function startGame() {
  if (!canLaunch.value || launching.value) return
  launching.value = true
  notice.value = '启动游戏依赖官方路径与鉴权流程；当前为结构化 Placeholder。'
  await refreshRunning()
  launching.value = false
}

function openGameSettings() {
  router.push('/game-settings')
}
</script>

<template>
  <div class="launcher-view">
    <img class="launcher-logo" :src="starwardLogo" alt="" />
    <div class="banner">
      <div class="banner__label">{{ game.displayName }}</div>
      <div class="banner__sub">{{ game.version ?? 'Unknown version' }} · {{ game.shortName }}</div>
    </div>

    <section class="notice-card glass-panel">
      <header class="notice-card__tabs">
        <button
          v-for="tab in (['events', 'notices', 'info'] as NoticeTab[])"
          :key="tab"
          :class="{ active: activeTab === tab }"
          @click="activeTab = tab"
        >
          {{ tab === 'events' ? 'Events' : tab === 'notices' ? 'Notices' : 'Info' }}
        </button>
        <span class="notice-card__horn">📢</span>
      </header>
      <div class="notice-card__list">
        <button v-for="item in notices[activeTab]" :key="item.title" class="notice-row" @click="$router.push('/tools/notice')">
          <span>{{ item.title }}</span>
          <span class="muted">{{ item.date }}</span>
        </button>
      </div>
    </section>

    <div class="launcher-actions">
      <button class="playtime-pill" @click="router.push('/tools/playtime-stats')">◷ 3h 27m</button>
      <div class="start-group">
        <button class="primary-button start-button" :disabled="!canLaunch" @click="startGame">
          {{ launchLabel }}
        </button>
        <button class="start-settings" title="启动器设置" @click="showStartSettings = !showStartSettings">⚙</button>
      </div>
      <div v-if="showStartSettings" class="start-settings-popover glass-panel">
        <strong>启动设置</strong>
        <button class="secondary-button" @click="openGameSettings">游戏设置</button>
        <button class="secondary-button" @click="router.push('/settings/download')">下载与路径</button>
        <button class="secondary-button" @click="router.push('/settings/general')">通用设置</button>
      </div>
      <div v-if="notice" class="launch-notice">{{ notice }}</div>
    </div>

    <FeatureBlock
      class="launcher-modules"
      title="启动器模块状态"
      subtitle="原版功能入口保留；可迁移项优先真实实现"
      status="partial"
    >
      <div class="module-grid">
        <button @click="router.push('/game-settings')">安装目录与修复</button>
        <button @click="router.push('/tools/install-game')">预下载/安装</button>
        <button @click="router.push('/tools/notice')">公告窗口</button>
        <button @click="router.push('/tools/background-manager')">背景管理</button>
        <button @click="router.push('/settings/about')">检查更新</button>
        <button @click="router.push('/tools/playtime-stats')">时长统计</button>
      </div>
    </FeatureBlock>
  </div>
</template>

<style scoped lang="scss">
.launcher-view {
  position: relative;
  min-height: 100%;
  padding-bottom: 24px;
}

.launcher-logo {
  position: absolute;
  right: 38px;
  top: 36px;
  width: 92px;
  height: 92px;
  object-fit: contain;
  opacity: 0.25;
  filter: drop-shadow(0 4px 16px rgba(0, 0, 0, 0.35));
  pointer-events: none;
}

.banner {
  position: absolute;
  left: 26px;
  top: 42px;
  color: rgba(255, 255, 255, 0.9);
  text-shadow: 0 2px 12px rgba(0, 0, 0, 0.5);
}

.banner__label {
  font-size: 26px;
  font-weight: 600;
}

.banner__sub {
  font-size: 12px;
  opacity: 0.78;
}

.notice-card {
  position: absolute;
  left: 26px;
  bottom: 84px;
  width: 380px;
  padding: 16px 18px 12px;
}

.notice-card__tabs {
  display: flex;
  gap: 20px;
  align-items: center;
  border-bottom: 1px solid rgba(255, 255, 255, 0.12);
  padding-bottom: 10px;

  button {
    border: 0;
    background: transparent;
    padding: 0 0 6px;
    color: rgba(255, 255, 255, 0.66);
    cursor: pointer;

    &.active {
      color: white;
      font-weight: 600;
      border-bottom: 2px solid var(--accent-strong);
    }
  }
}

.notice-card__horn {
  margin-left: auto;
  font-size: 14px;
}

.notice-row {
  width: 100%;
  display: flex;
  justify-content: space-between;
  gap: 16px;
  padding: 11px 0 8px;
  border: 0;
  background: transparent;
  text-align: left;
  cursor: pointer;

  &:hover span:first-child {
    color: var(--accent-strong);
  }
}

.launcher-actions {
  position: absolute;
  right: 28px;
  bottom: 26px;
  display: flex;
  align-items: center;
  gap: 14px;
}

.playtime-pill {
  border: 1px solid rgba(255, 255, 255, 0.12);
  border-radius: 999px;
  background: rgba(16, 22, 19, 0.64);
  padding: 10px 16px;
  cursor: pointer;
}

.start-group {
  display: flex;
  align-items: center;
  border-radius: 999px;
  overflow: hidden;
  box-shadow: 0 10px 30px rgba(0, 0, 0, 0.28);
}

.start-button {
  border-radius: 999px 0 0 999px;
  padding-right: 16px;
}

.start-settings {
  width: 46px;
  align-self: stretch;
  border: 0;
  border-left: 1px solid rgba(0, 0, 0, 0.16);
  background: linear-gradient(135deg, #d4bb99, #b8936a);
  cursor: pointer;
}

.start-settings-popover {
  position: absolute;
  right: 0;
  bottom: 62px;
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 14px;
  min-width: 170px;
}

.launch-notice {
  position: absolute;
  right: 0;
  bottom: 64px;
  width: 300px;
  padding: 10px 12px;
  border-radius: 10px;
  background: rgba(16, 22, 19, 0.84);
  font-size: 12px;
}

.launcher-modules {
  position: absolute;
  left: 430px;
  bottom: 84px;
  width: 380px;
}

.module-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;

  button {
    border: 1px solid var(--border);
    border-radius: 10px;
    background: rgba(255, 255, 255, 0.08);
    padding: 10px;
    cursor: pointer;
    text-align: left;

    &:hover {
      background: rgba(255, 255, 255, 0.16);
    }
  }
}
</style>
