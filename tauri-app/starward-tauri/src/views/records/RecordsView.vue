<script setup lang="ts">
import { computed, ref } from 'vue'
import FeatureBlock from '@/components/FeatureBlock.vue'

const game = ref('genshin')
const subPages: Record<string, Array<{ key: string; label: string }>> = {
  genshin: [
    { key: 'travelers-diary', label: '旅行者日志' },
    { key: 'spiral-abyss', label: '深境螺旋' },
    { key: 'imaginarium-theater', label: '幻想真境剧诗' },
    { key: 'stygian-onslaught', label: '幽境危战' },
  ],
  starrail: [
    { key: 'trailblaze-calendar', label: '开拓日历' },
    { key: 'simulated-universe', label: '模拟宇宙' },
    { key: 'forgotten-hall', label: '忘却之庭' },
    { key: 'pure-fiction', label: '虚构叙事' },
    { key: 'apocalyptic-shadow', label: '末日幻影' },
    { key: 'challenge-peak', label: '挑战巅峰' },
  ],
  zzz: [
    { key: 'interknot-monthly', label: '邦布月度报告' },
    { key: 'shiyu-defense', label: '式舆防卫战' },
    { key: 'deadly-assault', label: '危局强袭战' },
  ],
}
const currentSub = computed(() => subPages[game.value] ?? [])
</script>

<template>
  <div class="records-view">
    <FeatureBlock
      title="游戏记录 / 工具箱"
      subtitle="登录、角色、设备信息与 14 个记录子页"
      status="placeholder"
      note="外部 API、Cookie 安全存储与动态签名尚未迁移；角色与子页保留原版结构与模拟缓存数据。"
    >
      <div class="toolbar">
        <button
          v-for="item in [
            { key: 'genshin', label: '原神' },
            { key: 'starrail', label: '星穹铁道' },
            { key: 'zzz', label: '绝区零' },
          ]"
          :key="item.key"
          class="secondary-button"
          :class="{ active: game === item.key }"
          @click="game = item.key"
        >
          {{ item.label }}
        </button>
        <button class="secondary-button">Web 登录</button>
        <button class="secondary-button">手动 Cookie</button>
        <button class="secondary-button">更新设备信息</button>
      </div>
      <div class="record-layout">
        <aside class="glass-panel subnav">
          <button
            v-for="page in currentSub"
            :key="page.key"
            @click="$router.push(`/records/${game}/${page.key}`)"
          >
            {{ page.label }}
          </button>
        </aside>
        <section class="glass-panel panel">
          <h3>角色概览</h3>
          <p class="muted">UID：100000000 · 服务器：示例 · 数据时间：2026-03-14</p>
          <div class="role-card">
            <div class="role-avatar">角</div>
            <div><strong>示例角色</strong><div class="muted">冒险等阶 60</div></div>
          </div>
          <p class="muted">选择一个子页查看原版对应结构。真实 API 数据将在后续阶段接入。</p>
        </section>
      </div>
    </FeatureBlock>
  </div>
</template>

<style scoped lang="scss">
.toolbar {
  display: flex;
  gap: 8px;
  margin-bottom: 14px;
}

.record-layout {
  display: grid;
  grid-template-columns: 210px 1fr;
  gap: 14px;
  min-height: 340px;
}

.subnav {
  padding: 12px;
  display: flex;
  flex-direction: column;
  gap: 4px;

  button {
    text-align: left;
    border: 0;
    border-radius: 8px;
    background: transparent;
    padding: 9px 10px;
    cursor: pointer;

    &:hover {
      background: rgba(255, 255, 255, 0.1);
    }
  }
}

.panel {
  padding: 18px;
}

.role-card {
  display: flex;
  align-items: center;
  gap: 12px;
  margin: 16px 0;
}

.role-avatar {
  width: 54px;
  height: 54px;
  border-radius: 12px;
  background: linear-gradient(135deg, #a8c0d8, #4a5b72);
  display: grid;
  place-items: center;
}
</style>
