<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'

const props = defineProps<{ group?: string }>()
const route = useRoute()

const tools: Record<string, { title: string; desc: string; steps: string[] }> = {
  about: {
    title: '关于 / 更新',
    desc: '版本、预览版、检查更新、项目链接',
    steps: ['显示版本 0.1.0', '检查更新（Placeholder）', '打开原项目许可证信息'],
  },
  general: {
    title: '通用设置',
    desc: '语言、关闭窗口行为、账号切换器、视觉效果',
    steps: ['语言下拉框', '关闭窗口行为单选', '账号切换器开关', '视觉效果链接'],
  },
  download: {
    title: '下载设置',
    desc: '安装路径、硬链接、限速',
    steps: ['选择默认安装目录', '硬链接开关', '限速输入'],
  },
  fileManage: {
    title: '文件管理',
    desc: '用户数据目录、备份数据库、清缓存',
    steps: ['打开数据目录', '备份数据库', '清理缓存'],
  },
  screenshot: {
    title: '截图设置',
    desc: '热键、格式、质量、SDR、剪贴板、目录、测试截图',
    steps: ['截图热键输入', '格式选择', '质量滑块', '测试截图按钮'],
  },
  hotkey: {
    title: '快捷键',
    desc: 'Alt+S 显示主窗、Alt+D 截图、冲突检测',
    steps: ['显示主窗热键', '截图热键', '冲突提示'],
  },
  gamepad: {
    title: '手柄控制',
    desc: '手柄开关、模拟输入、guide/share 映射',
    steps: ['启用手柄', '启用模拟输入', '按键映射表', '实时测试'],
  },
  advanced: {
    title: '高级',
    desc: 'URL 协议注册/测试、RPC 状态、后台运行',
    steps: ['注册 starward://', '测试协议', 'RPC 状态', '后台运行开关'],
  },
  toolbox: {
    title: '工具箱',
    desc: 'ZZZGachaInfo、UIGF4、ImageViewWindow2',
    steps: ['打开角色池信息', '打开 UIGF 归档', '打开图片查看器'],
  },
  record: {
    title: '记录子页',
    desc: '原版 14 个游戏记录子页',
    steps: ['顶部角色信息', '时间范围筛选', '数据卡片', '详情列表'],
  },
  tool: {
    title: '工具窗口',
    desc: '独立功能窗口',
    steps: ['窗口标题栏', '主操作区', '状态提示'],
  },
}

const info = computed(
  () => tools[props.group ?? 'tool'] ?? tools[route.params.tool as string] ?? tools.tool!,
)
</script>

<template>
  <div class="glass-panel generic-placeholder">
    <h3>{{ info.title }}</h3>
    <p class="muted">{{ info.desc }}</p>
    <span class="placeholder-badge">结构化 Placeholder</span>
    <ol>
      <li v-for="step in info.steps" :key="step">{{ step }}</li>
    </ol>
    <div class="actions">
      <button class="secondary-button">打开</button>
      <button class="secondary-button">刷新</button>
      <button class="secondary-button">说明</button>
    </div>
    <p class="muted note">
      原版实现位于 Starward/Features 下对应页面；新版本保留入口、布局和交互流程，待真实服务接入后替换。
    </p>
  </div>
</template>

<style scoped lang="scss">
.generic-placeholder { padding: 18px; }
ol { margin: 14px 0; padding-left: 22px; line-height: 1.9; }
.actions { display: flex; gap: 8px; }
.note { margin-top: 14px; font-size: 12px; }
</style>
