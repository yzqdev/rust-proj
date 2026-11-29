<script setup lang="ts">
import { ref, computed } from 'vue'
import * as echarts from 'echarts/core'
import { BarChart } from 'echarts/charts'
import { GridComponent, TooltipComponent, MarkLineComponent } from 'echarts/components'
import { CanvasRenderer } from 'echarts/renderers'
import { useAppStore } from '../../stores/app'
import { useChart } from './useChart'

echarts.use([BarChart, GridComponent, TooltipComponent, MarkLineComponent, CanvasRenderer])

import type { GachaStatistics } from '../../shared/types/gacha'



const props = defineProps<{ stats: GachaStatistics }>()
const appStore = useAppStore()
const chartEl = ref<HTMLElement | null>(null)

/** 从 CSS 变量读取图表配色；依赖 isDark 保证主题切换时重算 */
function cssVar(name: string): string {
  return getComputedStyle(document.documentElement).getPropertyValue(name).trim()
}

const option = computed(() => {
  // 依赖 isDark 触发重算（主题切换后 CSS 变量已更新）
  void appStore.isDark
  const intervals = props.stats.fiveStarIntervals
  const average = props.stats.avgFiveStar ?? 0
  const axis = cssVar('--chart-axis')
  const split = cssVar('--chart-split')
  const bar = cssVar('--chart-bar')
  const soft = cssVar('--chart-bar-soft')
  const mark = cssVar('--chart-markline')
  const tipBg = cssVar('--chart-tooltip-bg')
  const tipText = cssVar('--chart-tooltip-text')
  const tipBorder = cssVar('--chart-tooltip-border')

  return {
    backgroundColor: 'transparent',
    animationDuration: 500,
    tooltip: {
      trigger: 'axis',
      backgroundColor: tipBg,
      borderColor: tipBorder,
      borderWidth: 1,
      textStyle: { color: tipText, fontSize: 12 },
      extraCssText: 'border-radius:8px;box-shadow:0 4px 14px rgba(0,0,0,.18);',
      formatter: (params: unknown) => {
        const list = params as Array<{ axisValue: string; value: number }>
        if (!list?.length) return ''
        return `${list[0].axisValue} 五星<br/><b style="font-size:15px">${list[0].value}</b> 抽`
      },
    },
    grid: { left: 38, right: 16, top: 20, bottom: 28 },
    xAxis: {
      type: 'category',
      data: intervals.map((_, index) => `#${index + 1}`),
      axisLabel: { color: axis, fontSize: 11 },
      axisLine: { lineStyle: { color: split } },
      axisTick: { show: false },
    },
    yAxis: {
      type: 'value',
      axisLabel: { color: axis, fontSize: 11 },
      splitLine: { lineStyle: { color: split } },
    },
    series: [
      {
        name: '五星抽数',
        type: 'bar',
        data: intervals.map((v) => ({
          value: v,
          itemStyle: { color: v > average ? soft : bar, borderRadius: [5, 5, 0, 0] },
        })),
        barMaxWidth: 28,
        markLine: {
          symbol: 'none',
          silent: true,
          label: {
            formatter: `平均 ${average.toFixed(1)}`,
            color: mark,
            fontSize: 11,
            position: 'insideEndTop',
          },
          data: [{ yAxis: average }],
          lineStyle: { color: mark, type: 'dashed', width: 1.5 },
        },
      },
    ],
  }
})
useChart(chartEl, option, computed(() => appStore.isDark))
</script>

<template>
  <div v-if="stats.fiveStarIntervals.length" ref="chartEl" class="chart-box"></div>
  <div v-else class="chart-empty">暂无五星出货数据，获取记录后展示抽卡走势</div>
</template>

<style scoped>
.chart-box {
  height: 230px;
  width: 100%;
}
.chart-empty {
  height: 230px;
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 12px;
  color: var(--app-muted);
}
</style>
