<script setup lang="ts">
import { ref } from 'vue'
import { useAppStore } from '@/stores/app'

const app = useAppStore()
const closeAction = ref('ask')
const messages: Record<string, string> = {
  zhCN: '简体中文',
  enUS: 'English',
  jaJP: '日本語',
}
const language = ref(app.settings.language)

async function saveLanguage() {
  await app.updateSetting('language', language.value)
}

async function saveCloseAction() {
  await app.updateSetting('closeAction', closeAction.value)
}
</script>

<template>
  <div class="glass-panel form-card">
    <h3>通用设置</h3>
    <div class="list-row">
      <div><strong>语言</strong><div class="muted">原版使用 12 种本地化资源</div></div>
      <select v-model="language" @change="saveLanguage">
        <option v-for="(label, value) in messages" :key="value" :value="value">{{ label }}</option>
      </select>
    </div>
    <div class="list-row">
      <div><strong>关闭窗口行为</strong><div class="muted">新版本先保存选择，托盘动作待接入</div></div>
      <select v-model="closeAction" @change="saveCloseAction">
        <option value="ask">每次询问</option>
        <option value="minimize">最小化到托盘</option>
        <option value="exit">直接退出</option>
      </select>
    </div>
    <div class="list-row">
      <div><strong>账号切换器</strong><div class="muted">需要安全存储凭据，当前 Placeholder</div></div>
      <span class="placeholder-badge">Placeholder</span>
    </div>
    <div class="list-row">
      <div><strong>视觉效果</strong><div class="muted">打开系统透明与动画效果设置</div></div>
      <button class="secondary-button" @click="$router.push('/settings/about')">查看说明</button>
    </div>
  </div>
</template>

<style scoped lang="scss">
.form-card { padding: 18px; }
select { border: 1px solid var(--border); border-radius: 8px; background: #1a211e; color: var(--text); padding: 7px 10px; }
</style>
