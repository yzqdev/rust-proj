<script setup lang="ts">
import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useAppStore } from '@/stores/app'
import { api } from '@/types/ipc'
import FeatureBlock from '@/components/FeatureBlock.vue'

const route = useRoute()
const router = useRouter()
const app = useAppStore()

const groups = [
  { key: 'about', label: '关于', path: '/settings/about' },
  { key: 'general', label: '通用', path: '/settings/general' },
  { key: 'download', label: '下载', path: '/settings/download' },
  { key: 'file-manage', label: '文件管理', path: '/settings/file-manage' },
  { key: 'screenshot', label: '截图', path: '/settings/screenshot' },
  { key: 'hotkey', label: '快捷键', path: '/settings/hotkey' },
  { key: 'gamepad', label: '手柄控制', path: '/settings/gamepad' },
  { key: 'advanced', label: '高级', path: '/settings/advanced' },
  { key: 'toolbox', label: '工具箱', path: '/settings/toolbox' },
]

const currentKey = computed(() => route.path.split('/')[2] ?? 'about')

async function toggleBlur() {
  const value = !app.settings.backgroundBlur
  await app.updateSetting('backgroundBlur', value)
  await api.placeholderInfo('backgroundBlur')
}
</script>

<template>
  <div class="settings-view">
    <FeatureBlock
      title="设置"
      subtitle="原版九组设置，采用左侧分组导航"
      status="partial"
      note="通用设置已接入 SQLite；系统级设置（热键、手柄、URL 协议、RPC）以结构化 Placeholder 保留。"
    >
      <div class="settings-layout">
        <aside class="glass-panel settings-nav">
          <button
            v-for="group in groups"
            :key="group.key"
            :class="{ active: currentKey === group.key }"
            @click="router.push(group.path)"
          >
            {{ group.label }}
          </button>
        </aside>
        <section class="settings-content">
          <RouterView />
          <div class="glass-panel quick-card">
            <h3>通用开关</h3>
            <div class="list-row">
              <div><strong>背景模糊</strong><div class="muted">近似原版透明材质效果</div></div>
              <button class="secondary-button" @click="toggleBlur">
                {{ app.settings.backgroundBlur ? '开启' : '关闭' }}
              </button>
            </div>
            <div class="list-row">
              <div><strong>语言</strong><div class="muted">当前：{{ app.settings.language }}（原版 12 种）</div></div>
              <button class="secondary-button">切换</button>
            </div>
          </div>
        </section>
      </div>
    </FeatureBlock>
  </div>
</template>

<style scoped lang="scss">
.settings-layout {
  display: grid;
  grid-template-columns: 180px 1fr;
  gap: 16px;
  min-height: 480px;
}
.settings-nav {
  padding: 12px;
  display: flex;
  flex-direction: column;
  gap: 4px;

  button {
    border: 0;
    border-radius: 8px;
    background: transparent;
    padding: 10px 12px;
    text-align: left;
    cursor: pointer;

    &:hover { background: rgba(255,255,255,.08); }
    &.active { background: rgba(214,184,150,.2); color: var(--accent-strong); }
  }
}
.quick-card { margin-top: 14px; padding: 18px; }
</style>
