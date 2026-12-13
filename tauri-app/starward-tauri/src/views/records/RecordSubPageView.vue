<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRoute } from 'vue-router'
import FeatureBlock from '@/components/FeatureBlock.vue'

const route = useRoute()

const pages: Record<string, { title: string; game: string; sections: string[]; metrics: string[] }> = {
  'travelers-diary': {
    title: '旅行者日志',
    game: '原神',
    sections: ['原石收入', '摩拉收入', '经验书', '武器强化', '委托奖励'],
    metrics: ['原石', '摩拉', '冒险经验'],
  },
  'spiral-abyss': {
    title: '深境螺旋',
    game: '原神',
    sections: ['本期战绩', '满星统计', '阵容记录', '层数详情'],
    metrics: ['满星层数', '战斗次数', '最高伤害'],
  },
  'imaginarium-theater': {
    title: '幻想真境剧诗',
    game: '原神',
    sections: ['活动概览', '幕次记录', '角色出场', '积分统计'],
    metrics: ['完成幕次', '获得星章', '总积分'],
  },
  'stygian-onslaught': {
    title: '幽境危战',
    game: '原神',
    sections: ['难度选择', '关卡记录', '阵容分析', '奖励统计'],
    metrics: ['通关难度', '战斗次数', '获得评级'],
  },
  'trailblaze-calendar': {
    title: '开拓日历',
    game: '星穹铁道',
    sections: ['星琼收入', '信用点', '燃料', '跃迁记录'],
    metrics: ['星琼', '信用点', '开拓力'],
  },
  'simulated-universe': {
    title: '模拟宇宙',
    game: '星穹铁道',
    sections: ['世界选择', '命途统计', '奇物记录', '通关次数'],
    metrics: ['通关次数', '最高世界', '宇宙碎片'],
  },
  'forgotten-hall': {
    title: '忘却之庭',
    game: '星穹铁道',
    sections: ['本期战绩', '星数统计', '队伍记录', '层数详情'],
    metrics: ['获得星数', '战斗次数', '最高回合'],
  },
  'pure-fiction': {
    title: '虚构叙事',
    game: '星穹铁道',
    sections: ['本期战绩', '得分统计', '队伍记录', '节点详情'],
    metrics: ['总得分', '战斗次数', '最高得分'],
  },
  'apocalyptic-shadow': {
    title: '末日幻影',
    game: '星穹铁道',
    sections: ['本期战绩', '稳定性', '队伍记录', '节点详情'],
    metrics: ['总得分', '战斗次数', '最高稳定性'],
  },
  'challenge-peak': {
    title: '挑战巅峰',
    game: '星穹铁道',
    sections: ['阶段记录', 'buff 选择', '队伍记录', '得分详情'],
    metrics: ['最高阶段', '总得分', '战斗次数'],
  },
  'interknot-monthly': {
    title: '邦布月度报告',
    game: '绝区零',
    sections: ['菲林收入', '丁尼收入', '抽卡消耗', '体力使用'],
    metrics: ['菲林', '丁尼', '抽卡数'],
  },
  'shiyu-defense': {
    title: '式舆防卫战',
    game: '绝区零',
    sections: ['赛季战绩', '节点记录', '队伍记录', '评分详情'],
    metrics: ['获得星数', '战斗次数', '最高评分'],
  },
  'deadly-assault': {
    title: '危局强袭战',
    game: '绝区零',
    sections: ['赛季战绩', '难度记录', '队伍记录', '评分详情'],
    metrics: ['通关难度', '战斗次数', '最高评分'],
  },
}

const pageKey = computed(() => (route.params.page as string) ?? 'travelers-diary')
const info = computed(() => pages[pageKey.value] ?? pages['travelers-diary']!)
const range = ref('current')
const activeSection = ref(0)
</script>

<template>
  <FeatureBlock
    :title="info.title"
    :subtitle="`${info.game} · 游戏记录子页`"
    status="placeholder"
    note="原版从对应记录 API 拉取并缓存到 SQLite；当前保留页面结构、筛选和数据卡片，等待真实 API 与缓存服务接入。"
  >
    <div class="toolbar">
      <button
        v-for="item in [
          { key: 'current', label: '本期' },
          { key: 'previous', label: '上期' },
          { key: 'history', label: '历史' },
        ]"
        :key="item.key"
        class="secondary-button"
        :class="{ active: range === item.key }"
        @click="range = item.key"
      >
        {{ item.label }}
      </button>
      <button class="secondary-button">刷新</button>
      <button class="secondary-button">导出</button>
    </div>

    <div class="metrics">
      <div v-for="metric in info.metrics" :key="metric" class="glass-panel metric">
        <span class="muted">{{ metric }}</span>
        <strong>—</strong>
      </div>
    </div>

    <div class="content-grid">
      <aside class="glass-panel section-nav">
        <button
          v-for="(section, index) in info.sections"
          :key="section"
          :class="{ active: activeSection === index }"
          @click="activeSection = index"
        >
          {{ section }}
        </button>
      </aside>
      <section class="glass-panel detail">
        <h3>{{ info.sections[activeSection] }}</h3>
        <div class="skeleton" v-for="n in 5" :key="n"></div>
        <p class="muted">数据区（Placeholder）· 原版对应 XAML 与 Service 已记录在 page-inventory.md</p>
      </section>
    </div>
  </FeatureBlock>
</template>

<style scoped lang="scss">
.toolbar { display: flex; gap: 8px; margin-bottom: 14px; }
.metrics { display: grid; grid-template-columns: repeat(3, 1fr); gap: 12px; margin-bottom: 14px; }
.metric { padding: 14px; display: flex; flex-direction: column; gap: 6px; strong { font-size: 22px; } }
.content-grid { display: grid; grid-template-columns: 200px 1fr; gap: 14px; min-height: 320px; }
.section-nav { padding: 12px; display: flex; flex-direction: column; gap: 4px; button { border: 0; border-radius: 8px; background: transparent; padding: 9px; text-align: left; cursor: pointer; &:hover { background: rgba(255,255,255,.08); } &.active { background: rgba(214,184,150,.2); } } }
.detail { padding: 18px; h3 { margin-top: 0; } }
.skeleton { height: 34px; margin-top: 10px; border-radius: 8px; background: rgba(255,255,255,.06); }
</style>
