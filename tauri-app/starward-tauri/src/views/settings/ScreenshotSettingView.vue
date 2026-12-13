<script setup lang="ts">
import { ref } from 'vue'
import { useAppStore } from '@/stores/app'
import { api } from '@/types/ipc'

const app = useAppStore()
const format = ref('png')
const quality = ref(90)
const sdr = ref(true)
const clipboard = ref(false)
const message = ref('')

async function saveFormat() {
  await app.saveSettingRaw('screenshotFormat', format.value)
  message.value = `已保存截图格式：${format.value}`
}

async function saveQuality() {
  await app.saveSettingRaw('screenshotQuality', String(quality.value))
}

async function saveSdr() {
  await app.saveSettingRaw('screenshotSdr', String(sdr.value))
}

async function saveClipboard() {
  await app.saveSettingRaw('screenshotClipboard', String(clipboard.value))
}

async function testCapture() {
  message.value = await api.placeholderInfo('screen-capture')
}
</script>

<template>
  <div class="glass-panel form-card">
    <h3>截图设置</h3>
    <div class="list-row">
      <div><strong>保存格式</strong><div class="muted">原版支持 PNG / AVIF / JXL</div></div>
      <select v-model="format" @change="saveFormat">
        <option value="png">PNG</option>
        <option value="avif">AVIF（Placeholder）</option>
        <option value="jxl">JXL（Placeholder）</option>
      </select>
    </div>
    <div class="list-row">
      <div><strong>质量</strong><div class="muted">当前：{{ quality }}</div></div>
      <input v-model.number="quality" type="range" min="1" max="100" @change="saveQuality" />
    </div>
    <div class="list-row">
      <div><strong>转换为 SDR</strong><div class="muted">原版依赖 Win2D 色彩管理</div></div>
      <input v-model="sdr" type="checkbox" @change="saveSdr" />
    </div>
    <div class="list-row">
      <div><strong>复制到剪贴板</strong><div class="muted">截图后自动复制</div></div>
      <input v-model="clipboard" type="checkbox" @change="saveClipboard" />
    </div>
    <div class="list-row">
      <div><strong>测试截图</strong><div class="muted">Windows.Graphics.Capture 尚未迁移</div></div>
      <button class="primary-button" @click="testCapture">测试</button>
    </div>
    <p v-if="message" class="muted">{{ message }}</p>
  </div>
</template>

<style scoped lang="scss">
.form-card { padding: 18px; }
select { border: 1px solid var(--border); border-radius: 8px; background: #1a211e; color: var(--text); padding: 7px 10px; }
</style>
