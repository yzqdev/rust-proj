<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import FeatureBlock from '@/components/FeatureBlock.vue'

const route = useRoute()

const tools: Record<string, { title: string; desc: string; toolbar: string[]; columns: string[] }> = {
  'uigf': {
    title: 'UIGF v4 跨游戏归档',
    desc: '原版 UIGF4GachaWindow：导入/导出多游戏抽卡归档',
    toolbar: ['选择文件', '导入', '导出', '校验格式'],
    columns: ['游戏', 'UID', '卡池', '抽数', '状态'],
  },
  'cloud-gacha': {
    title: '云游戏抽卡链接',
    desc: '原版 CloudGameGachaWindow：从云游戏获取抽卡链接',
    toolbar: ['检测云游戏', '获取链接', '同步记录'],
    columns: ['游戏', '链接状态', '最近同步'],
  },
  'notice': {
    title: '公告窗口',
    desc: '原版 GameNoticeWindow：WebView2 公告页与 DOM 注入',
    toolbar: ['活动', '公告', '刷新', '打开原页面'],
    columns: ['标题', '日期', '类型'],
  },
  'background-manager': {
    title: '背景管理',
    desc: '原版 BackgroundViewPage/Window：图片/视频筛选、排序、多选删除',
    toolbar: ['全部', '图片', '视频', '按时间', '按大小', '删除'],
    columns: ['缩略图', '文件名', '大小', '类型', '时间'],
  },
  'image-viewer': {
    title: '图片查看器',
    desc: '原版 ImageViewWindow2：图片预览、缩放、信息、文件操作',
    toolbar: ['上一张', '下一张', '放大', '缩小', '复制', '删除'],
    columns: ['文件名', '尺寸', '格式', '时间'],
  },
  'batch-convert': {
    title: '图片批量转换',
    desc: '原版 ImageBatchConvertWindow：PNG/AVIF/JXL 转换与质量设置',
    toolbar: ['添加文件', '添加文件夹', '开始转换', '取消'],
    columns: ['文件名', '目标格式', '质量', '状态'],
  },
  'capture-info': {
    title: '截图捕获信息',
    desc: '原版 ScreenCaptureInfoWindow：捕获结果与色彩信息',
    toolbar: ['测试捕获', '复制到剪贴板', '打开目录'],
    columns: ['属性', '值'],
  },
  'url-protocol-test': {
    title: 'URL 协议测试',
    desc: '原版 TestUrlProtocolWindow：starward:// 深链调试',
    toolbar: ['注册协议', '测试 startgame', '测试 playtime', '清除注册'],
    columns: ['动词', '参数', '结果'],
  },
  'zzz-gacha-info': {
    title: '绝区零角色池信息',
    desc: '原版 ZZZGachaInfoWindow：抓取角色池信息并导出',
    toolbar: ['抓取', '切换语言', '导出', '打开社区'],
    columns: ['角色', '卡池', '概率', '语言'],
  },
  'gamepad-test': {
    title: '手柄输入测试',
    desc: '原版 SimulateInputTipsWindow：GameInput 实时测试',
    toolbar: ['开始测试', '重置映射', '模拟输入'],
    columns: ['按键', '映射', '状态'],
  },
  'install-game': {
    title: '安装游戏',
    desc: '原版 InstallGameDialog / PreDownloadDialog：安装路径与下载进度',
    toolbar: ['选择目录', '检查空间', '开始安装', '暂停'],
    columns: ['项目', '状态', '进度'],
  },
}

const toolKey = computed(() => (route.params.tool as string) ?? 'notice')
const info = computed(() => tools[toolKey.value] ?? tools.notice!)
</script>

<template>
  <FeatureBlock
    :title="info.title"
    :subtitle="info.desc"
    status="placeholder"
    note="工具窗口按原版结构保留工具栏、数据列与操作入口；具体系统能力或外部服务尚未迁移。"
  >
    <div class="toolbar">
      <button v-for="action in info.toolbar" :key="action" class="secondary-button">{{ action }}</button>
    </div>
    <div class="glass-panel table">
      <div class="table__head">
        <span v-for="column in info.columns" :key="column">{{ column }}</span>
      </div>
      <div v-for="n in 5" :key="n" class="table__row">
        <span v-for="column in info.columns" :key="column" class="muted">{{ column }} {{ n }}</span>
      </div>
    </div>
  </FeatureBlock>
</template>

<style scoped lang="scss">
.toolbar { display: flex; gap: 8px; flex-wrap: wrap; margin-bottom: 14px; }
.table { padding: 10px 14px; }
.table__head, .table__row { display: grid; grid-auto-flow: column; grid-auto-columns: 1fr; gap: 8px; padding: 9px 0; border-bottom: 1px solid rgba(255,255,255,.06); }
.table__head { color: var(--text-muted); }
</style>
