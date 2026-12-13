<script setup lang="ts">
import FeatureBlock from '@/components/FeatureBlock.vue'
import { useAppStore } from '@/stores/app'

const app = useAppStore()
const rows = [
  { label: '安装目录', value: app.currentGame().installPath ?? '未检测到安装目录', action: '定位' },
  { label: '游戏版本', value: app.currentGame().version ?? '未知', action: '刷新' },
  { label: '语音语言', value: '简体中文', action: '修改' },
  { label: '启动参数', value: '无', action: '编辑' },
  { label: 'DX12', value: '跟随游戏配置', action: '说明' },
  { label: '原神 HDR 亮度', value: '未配置', action: '设置' },
]
</script>

<template>
  <FeatureBlock
    title="游戏设置"
    :subtitle="app.currentGame().displayName"
    status="partial"
    note="路径和版本来自新项目配置；HDR 与启动参数中的 Windows 注册表/鉴权部分尚未迁移。"
  >
    <div class="settings-list">
      <div v-for="row in rows" :key="row.label" class="list-row">
        <div>
          <strong>{{ row.label }}</strong>
          <div class="muted">{{ row.value }}</div>
        </div>
        <button class="secondary-button">{{ row.action }}</button>
      </div>
    </div>
  </FeatureBlock>
</template>
