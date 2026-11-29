<script setup lang="ts">
import { computed } from 'vue'
import { DataAnalysis, MagicStick, Timer, StarFilled } from '@element-plus/icons-vue'
import SectionCard from '../common/SectionCard.vue'
import GachaChart from '../charts/GachaChart.vue'
import FiveStarDistributionChart from '../charts/FiveStarDistributionChart.vue'
import { useGachaStore } from '../../stores/gacha'
import { CARD_POOLS } from '../../shared/constants'
import type { GachaStatistics } from '../../shared/types/gacha'
import { formatInteger, formatPercent, formatDraws } from '../../utils/format'

const props = defineProps<{ stats: GachaStatistics }>()
const gachaStore = useGachaStore()

const fivePercent = computed(() =>
  props.stats.maxPityFiveStar
    ? Math.min(100, (props.stats.sinceLastFiveStar / props.stats.maxPityFiveStar) * 100)
    : 0)
const luckRounded = computed(() =>
  Math.round(Math.min(100, Math.max(0, props.stats.luck.luckValue))))

const fmtProgress = (v: number) => `${v.toFixed(0)}%`

async function switchPool(id: number): Promise<void> {
  if (gachaStore.currentPoolId === id) return
  gachaStore.currentPoolId = id
  await gachaStore.refreshStats()
}

/**
 * 五星条形：复刻原版 WaveTools 的 CountToProgressWidthConverter 与
 * CountToProgressBackgroundColorConverter（见 Converter/GachaConverter.cs）。
 * 宽度固定以五星保底 80 抽为分母（非列表最大值），颜色按抽数分段。
 */
const BAR_DENOMINATOR = 80
function barStyle(count: number) {
  const width = Math.min(100, (count / BAR_DENOMINATOR) * 100)
  let background: string
  if (count >= 0 && count <= 40) background = 'rgba(0, 224, 121, 0.6)'       // #00E079 · 0x99
  else if (count >= 41 && count <= 70) background = 'rgba(200, 60, 35, 0.6)'  // #C83C23 · 0x99
  else if (count >= 71 && count <= 80) background = 'rgba(139, 0, 0, 0.92)'   // DarkRed
  else background = 'transparent'
  return { width: `${width}%`, background }
}

/** 右栏抽卡记录（倒序，按星级着色） */
const recentRecords = computed(() => props.stats.records.slice(0, 200))
function recClass(q: number): string {
  return q >= 5 ? 'rec-5' : q === 4 ? 'rec-4' : q === 3 ? 'rec-3' : q === 2 ? 'rec-2' : 'rec-1'
}
const fmtDate = (t: string) => t.length >= 16 ? t.slice(0, 16) : t
</script>

<template>
  <div class="analysis-view space-y-4">
    <!-- 卡池横向 Tab（切换当前卡池，功能同原下拉框） -->
    <div class="pool-tabs">
      <button
        v-for="pool in CARD_POOLS"
        :key="pool.cardPoolId"
        class="pool-tab"
        :class="{ active: gachaStore.currentPoolId === pool.cardPoolId }"
        @click="switchPool(pool.cardPoolId)"
      >{{ pool.cardPoolType }}</button>
    </div>

    <!-- 三栏主体 -->
    <div class="analysis-grid">
      <!-- 左栏：信息卡堆叠 -->
      <div>
        <div class="info-card">
          <div class="info-card__title"><el-icon><DataAnalysis /></el-icon>基础信息</div>
          <div class="info-card__row"><span>UID</span><b>{{ stats.uid }}</b></div>
          <div class="info-card__row"><span>总抽数</span><b>{{ formatInteger(stats.totalCount) }}</b></div>
          <div class="info-card__row"><span>五星/四星次数</span><b>{{ stats.fiveStarCount }} / {{ stats.fourStarCount }}</b></div>
          <div class="info-card__row"><span>预计消耗</span><b>{{ formatInteger(stats.estimatedCost) }} 星声</b></div>
        </div>

        <div class="info-card">
          <div class="info-card__title">
            <el-icon><MagicStick /></el-icon>欧非分析
            <span class="badge" :class="luckRounded >= 60 ? 'badge--gold' : luckRounded < 40 ? 'badge--red' : 'badge--green'">{{ stats.luck.rating }}</span>
          </div>
          <div class="flex items-center gap-2 text-[11px] text-[var(--app-muted)]">
            <span>非</span>
            <div class="flex-1"><el-progress :percentage="luckRounded" :stroke-width="8" color="var(--color-rarity-5)" :show-text="false" /></div>
            <span>欧</span>
          </div>
          <div class="info-card__text mt-2">{{ stats.luck.scoreText }}</div>
          <div class="info-card__text">{{ stats.luck.avgDetailText }}</div>
          <div class="info-card__text">{{ stats.luck.offRateText }}</div>
          <div class="info-card__text">{{ stats.luck.percentileText }}</div>
          <div class="info-card__text"><span class="muted">{{ stats.luck.commentText }}</span></div>
        </div>

        <div class="info-card">
          <div class="info-card__title"><el-icon><StarFilled /></el-icon>详细统计</div>
          <div v-if="stats.isCharacterEventPool" class="info-card__text">
            <span class="badge badge--red">歪了 {{ stats.failCount }}</span>
            不歪 {{ stats.upCount }} · 大保底 {{ stats.guaranteedCount }}
          </div>
          <div class="info-card__row"><span>五星平均</span><b class="text-rarity-5">{{ formatDraws(stats.avgFiveStar) }} 抽</b></div>
          <div v-if="stats.isCharacterEventPool" class="info-card__row"><span>UP 平均</span><b>{{ formatDraws(stats.avgUpStar) }} 抽</b></div>
          <div class="info-card__row"><span>五星/四星率</span><b>{{ formatPercent(stats.fiveStarRate) }} / {{ formatPercent(stats.fourStarRate) }}</b></div>
          <div class="info-card__row"><span>最近五星</span><b>{{ stats.latestFiveStarTime ?? '无' }}</b></div>
        </div>

        <div class="info-card">
          <div class="info-card__title"><el-icon><Timer /></el-icon>距离上一个五星已垫 {{ stats.sinceLastFiveStar }} 发</div>
          <div class="text-[11px] text-[var(--app-muted)] mb-1">保底 {{ stats.maxPityFiveStar }} 发 · {{ fmtProgress(fivePercent) }}</div>
          <el-progress :percentage="fivePercent" :stroke-width="8" color="var(--color-success)" :format="fmtProgress" />
        </div>
      </div>

      <!-- 中栏：五星出货条形列表 -->
      <div>
        <div class="info-card">
          <div class="info-card__title"><el-icon><StarFilled /></el-icon>抽卡详情</div>
          <div class="flex text-[11px] text-[var(--app-muted)] mb-2 px-1">
            <span class="w-[56px] shrink-0">名称</span>
            <span class="flex-1">信息</span>
            <span class="w-[34px] text-right">抽数</span>
          </div>
          <el-tooltip
            v-for="d in stats.fiveStarDetails"
            :key="d.name + d.time + d.count"
            :content="`${d.name} · ${d.time}`"
            placement="top"
          >
            <div class="five-bar-row">
              <span class="five-bar-row__name">{{ d.name }}</span>
              <div class="five-bar-row__track"><div class="five-bar-row__fill" :style="barStyle(d.count)"></div></div>
              <span class="five-bar-row__count">{{ d.count }}</span>
              <span class="five-bar-row__pity">{{ d.pity }}</span>
            </div>
          </el-tooltip>
          <div v-if="!stats.fiveStarDetails.length" class="text-xs text-[var(--app-muted)] py-6 text-center">暂无五星出货记录</div>
        </div>
      </div>

      <!-- 右栏：抽卡记录表 -->
      <div>
        <div class="info-card">
          <div class="info-card__title"><el-icon><DataAnalysis /></el-icon>抽卡记录</div>
          <div class="record-grid-head"><span>名称</span><span class="text-center">星级</span><span class="text-right">日期</span></div>
          <div class="max-h-[560px] overflow-auto pr-1">
            <div v-for="(r, i) in recentRecords" :key="r.id || i" class="record-grid-row" :class="recClass(r.qualityLevel)">
              <span class="rec-name" :title="r.name">{{ r.name }}</span>
              <span class="rec-star">{{ r.qualityLevel }}</span>
              <span class="rec-date">{{ fmtDate(r.time) }}</span>
            </div>
            <div v-if="!recentRecords.length" class="text-xs text-[var(--app-muted)] py-6 text-center">暂无抽卡记录</div>
          </div>
        </div>
      </div>
    </div>

    <!-- 保留现有内容：图表分析 -->
    <SectionCard title="抽卡走势与分布" :icon="DataAnalysis" subtitle="基于真实抽卡数据">
      <div class="grid gap-3 lg:grid-cols-2">
        <div><div class="text-xs text-[var(--app-muted)] mb-1">五星出货间隔</div><GachaChart :stats="stats" /></div>
        <div><div class="text-xs text-[var(--app-muted)] mb-1">间隔区间分布</div><FiveStarDistributionChart :stats="stats" /></div>
      </div>
    </SectionCard>
  </div>
</template>
