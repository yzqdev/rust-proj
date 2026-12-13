<script setup lang="ts">
import { computed, ref } from 'vue'
import { useAppStore } from '@/stores/app'
import { api } from '@/types/ipc'
import rarity3 from '@/assets/gacha/Rarity_3_Background.png'
import rarity4 from '@/assets/gacha/Rarity_4_Background.png'
import rarity5 from '@/assets/gacha/Rarity_5_Background.png'

const app = useAppStore()
const uid = ref('100000000')
const updateMenu = ref(false)
const settingsMenu = ref(false)
const itemStatsOpen = ref(false)
const currentBanner = ref(0)
const itemTab = ref<5 | 4>(5)
const message = ref('')

interface GachaItem {
  name: string
  pity: number
  up: boolean
  count: number
}

interface BannerStats {
  name: string
  count: number
  range: string
  avg5: string
  avgHint: string
  count5: number
  ratio5: string
  count4: number
  ratio4: string
  count3: number
  ratio3: string
  items5: GachaItem[]
  items4: GachaItem[]
}

const bannerNames: Record<string, string[]> = {
  hk4e_cn: ['角色活动祈愿', '武器活动祈愿', '常驻祈愿', '新手祈愿'],
  hkrpg_cn: ['角色跃迁', '光锥跃迁', '常驻跃迁', '新手跃迁'],
  nap_cn: ['独家频段', '常驻频段', '邦布频段'],
}

function makeStats(name: string, index: number): BannerStats {
  return {
    name,
    count: 180 + index * 36,
    range: `2025/12/01 10:00:00 - 2026/03/14 20:00:00`,
    avg5: (78.5 - index * 3.2).toFixed(2),
    avgHint: index === 0 ? ' up' : '',
    count5: 3 + index,
    ratio5: `${(1.67 + index * 0.2).toFixed(2)}%`,
    count4: 14 + index * 2,
    ratio4: `${(7.78 + index * 0.5).toFixed(2)}%`,
    count3: 163 - index * 4,
    ratio3: `${(90.55 - index * 0.7).toFixed(2)}%`,
    items5: [
      { name: index % 2 ? '五星武器·示例' : '五星角色·示例', pity: 78, up: true, count: 1 },
      { name: '五星角色·常驻', pity: 62, up: false, count: 2 },
      { name: '五星武器·常驻', pity: 88, up: false, count: 1 },
    ],
    items4: [
      { name: '四星角色·示例 A', pity: 12, up: true, count: 2 },
      { name: '四星角色·示例 B', pity: 8, up: false, count: 3 },
      { name: '四星武器·示例', pity: 20, up: false, count: 1 },
    ],
  }
}

const stats = computed<BannerStats[]>(() => {
  const names = bannerNames[app.currentGameId] ?? bannerNames.hk4e_cn!
  return names.map((name, i) => makeStats(name, i))
})

const rarityBackground = (rarity: number) =>
  rarity === 5 ? rarity5 : rarity === 4 ? rarity4 : rarity3

async function updateRecords(mode = 'default') {
  await api.placeholderInfo(`gacha-update-${mode}`)
  message.value = '抽卡记录同步依赖官方接口与 URL，当前为结构化 Placeholder。'
  updateMenu.value = false
}

async function openTool(tool: string) {
  await api.placeholderInfo(tool)
  message.value = `${tool} 功能尚未迁移，入口已按原版保留。`
  settingsMenu.value = false
}
</script>

<template>
  <div class="gacha-view">
    <header class="gacha-header">
      <h1 class="page-title">{{ app.currentGame().id === 'nap_cn' ? '调频记录' : app.currentGame().id === 'hkrpg_cn' ? '跃迁记录' : '祈愿记录' }}</h1>
      <div class="header-actions">
        <select v-model="uid" class="uid-select" title="账号 UID">
          <option value="100000000">100000000</option>
          <option value="200000000">200000000（示例）</option>
        </select>

        <div class="menu-wrap">
          <button class="primary-button" @click="updateRecords()">⟳ 更新记录</button>
          <button class="primary-button split-caret" @click="updateMenu = !updateMenu">▾</button>
          <div v-if="updateMenu" class="menu glass-panel">
            <button @click="updateRecords('cache')">更新保存的 URL</button>
            <button @click="updateRecords('all')">更新全部</button>
            <button @click="updateRecords('url')">输入 URL</button>
            <button @click="$router.push('/tools/cloud-gacha')">通过云游戏</button>
          </div>
        </div>

        <div class="menu-wrap">
          <button class="secondary-button" @click="settingsMenu = !settingsMenu">⚙ 设置</button>
          <div v-if="settingsMenu" class="menu glass-panel">
            <button @click="openTool('copy-gacha-url')">复制 URL</button>
            <button @click="openTool('delete-cache')">删除缓存文件夹</button>
            <button @click="openTool('gacha-language')">物品名称语言</button>
            <button @click="$router.push('/tools/uigf')">导入/导出 · UIGF v4.2</button>
            <button @click="openTool('hide-banners')">隐藏卡池</button>
            <button @click="openTool('delete-records')">删除记录</button>
          </div>
        </div>

        <button class="stats-toggle" title="物品统计" @click="itemStatsOpen = !itemStatsOpen">◧</button>
      </div>
    </header>

    <div class="gacha-body">
      <div class="stats-scroll">
        <div class="stats-strip">
          <article
            v-for="(card, index) in stats"
            :key="card.name"
            class="stat-card glass-panel"
            :class="{ active: currentBanner === index }"
            @click="currentBanner = index"
          >
            <div class="stat-card__head">
              <span class="stat-card__name">{{ card.name }}</span>
              <span class="stat-card__count">{{ card.count }}</span>
            </div>
            <div class="stat-card__range">{{ card.range }}</div>
            <div class="separator"></div>
            <div class="stat-row green"><span>5★ 平均{{ card.avgHint }}</span><strong>{{ card.avg5 }}</strong></div>
            <div class="stat-row orange"><span>5★ 统计</span><strong>{{ card.count5 }} [{{ card.ratio5 }}]</strong></div>
            <div class="stat-row purple"><span>4★ 统计</span><strong>{{ card.count4 }} [{{ card.ratio4 }}]</strong></div>
            <div class="stat-row blue"><span>3★ 统计</span><strong>{{ card.count3 }} [{{ card.ratio3 }}]</strong></div>
            <div class="separator"></div>
            <div class="segmented">
              <button :class="{ active: itemTab === 5 }" @click.stop="itemTab = 5">5★</button>
              <button :class="{ active: itemTab === 4 }" @click.stop="itemTab = 4">4★</button>
            </div>
            <div class="item-list">
              <div
                v-for="item in itemTab === 5 ? card.items5 : card.items4"
                :key="item.name"
                class="item-row"
                :title="item.name"
              >
                <span class="item-icon" :class="itemTab === 5 ? 'r5' : 'r4'"></span>
                <span class="item-name">{{ item.name }}</span>
                <em v-if="item.up" class="up">up!</em>
                <span class="pity">{{ item.pity }}</span>
              </div>
            </div>
          </article>
        </div>
        <p v-if="message" class="muted action-message">{{ message }}</p>
      </div>

      <aside v-if="itemStatsOpen" class="item-stats glass-panel">
        <header><strong>物品统计</strong><button @click="itemStatsOpen = false">×</button></header>
        <div class="item-grid">
          <div v-for="n in 12" :key="n" class="item-cell" :style="{ backgroundImage: `url(${rarityBackground(n % 3 === 0 ? 5 : n % 3 === 1 ? 4 : 3)})` }">
            <span class="item-count">{{ n }}</span>
          </div>
        </div>
      </aside>
    </div>

    <p class="muted footer-note">原版页面结构：统计卡片横向排列 + 右侧物品统计侧栏；外部同步与真实记录仍为 Placeholder。</p>
  </div>
</template>

<style scoped lang="scss">
.gacha-view { padding: 0 0 20px 0; min-height: 100%; padding-top: 72px; }
.gacha-header { height: 56px; display: flex; align-items: center; justify-content: space-between; padding: 0 24px; border-bottom: 1px solid rgba(255,255,255,.08); }
.gacha-header .page-title { font-size: 20px; }
.header-actions { display: flex; align-items: center; gap: 10px; }
.uid-select { min-width: 140px; height: 32px; border-radius: 8px; border: 1px solid var(--border); background: rgba(0,0,0,.24); color: var(--text); padding: 0 10px; }
.menu-wrap { position: relative; display: flex; }
.split-caret { border-radius: 0 999px 999px 0; padding: 8px 12px; margin-left: 1px; }
.menu { position: absolute; top: 40px; right: 0; z-index: 50; min-width: 190px; padding: 6px; display: flex; flex-direction: column; button { border: 0; background: transparent; color: var(--text); text-align: left; padding: 9px 10px; border-radius: 7px; cursor: pointer; &:hover { background: rgba(255,255,255,.1); } } }
.stats-toggle { width: 32px; height: 32px; border-radius: 16px 0 0 16px; border: 0; background: var(--accent); color: #2d271d; cursor: pointer; font-size: 16px; }
.gacha-body { display: flex; gap: 12px; padding: 16px 20px 0; }
.stats-scroll { flex: 1; overflow-x: auto; padding-bottom: 12px; }
.stats-strip { display: flex; gap: 12px; min-height: 420px; align-items: flex-start; }
.stat-card { width: 286px; flex: 0 0 286px; padding: 12px 14px; border-radius: 10px; cursor: pointer; &.active { border-color: rgba(214,184,150,.55); box-shadow: inset 0 0 0 1px rgba(214,184,150,.22), var(--shadow); } }
.stat-card__head { display: flex; justify-content: space-between; font-size: 16px; }
.stat-card__name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.stat-card__range { font-size: 12px; color: var(--text-muted); margin-top: 4px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.separator { height: 1px; background: rgba(255,255,255,.1); margin: 8px 0; }
.stat-row { display: flex; justify-content: space-between; margin: 5px 0; font-size: 12px; &.green strong { color: #55c98a; } &.orange strong { color: #ffa500; } &.purple strong { color: #c864e0; } &.blue strong { color: #5eaaed; } }
.segmented { display: flex; border-radius: 7px; overflow: hidden; border: 1px solid var(--border); button { flex: 1; border: 0; background: rgba(255,255,255,.06); padding: 5px; color: var(--text-muted); cursor: pointer; &.active { background: rgba(214,184,150,.22); color: var(--text); } } }
.item-list { margin-top: 8px; max-height: 260px; overflow-y: auto; }
.item-row { height: 28px; display: grid; grid-template-columns: 28px 1fr auto 22px; align-items: center; gap: 6px; position: relative; font-size: 12px; }
.item-icon { width: 28px; height: 28px; border-radius: 4px; background: linear-gradient(135deg, #5eaaed, #254a75); &.r5 { background: linear-gradient(135deg, #ffd27f, #a55a12); } &.r4 { background: linear-gradient(135deg, #d89bf0, #5b2f80); } }
.item-name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.up { color: #ffa500; font-style: italic; font-size: 11px; }
.pity { text-align: right; }
.item-stats { width: 508px; flex: 0 0 508px; padding: 12px 20px; header { display: flex; justify-content: space-between; align-items: center; button { border: 0; background: transparent; color: var(--text); font-size: 20px; cursor: pointer; } } }
.item-grid { display: grid; grid-template-columns: repeat(6, 1fr); gap: 6px; margin-top: 12px; }
.item-cell { aspect-ratio: 80/97; background-size: cover; display: flex; align-items: flex-end; justify-content: center; border-radius: 8px; }
.item-count { font-size: 12px; background: rgba(0,0,0,.55); padding: 2px 8px; border-radius: 8px; margin-bottom: 4px; }
.action-message { margin: 12px 0 0 2px; }
.footer-note { padding: 0 24px; font-size: 11px; }
</style>
