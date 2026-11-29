<script setup lang="ts">
import { ref, computed } from 'vue'
import * as echarts from 'echarts/core'
import { BarChart } from 'echarts/charts'
import { GridComponent, TooltipComponent } from 'echarts/components'
import { CanvasRenderer } from 'echarts/renderers'
import { useAppStore } from '../../stores/app'
import { useChart } from './useChart'

echarts.use([BarChart, GridComponent, TooltipComponent, CanvasRenderer])

import type { GachaStatistics } from '../../shared/types/gacha'



const props = defineProps<{ stats: GachaStatistics }>()
const appStore = useAppStore()
const chartEl = ref<HTMLElement | null>(null)

function cssVar(name: string): string {
  return getComputedStyle(document.documentElement).getPropertyValue(name).trim()
}

/** 按真实五星间隔分桶：<40 / 40-50 / 50-60 / 60-70 / 70-80 / 80+ */
const buckets = computed(() => {
  const ranges = [
    { label: '<40', test: (v: number) => v < 40 },
    { label: '40-50', test: (v: number) => v >= 40 && v < 50 },
    { label: '50-60', test: (v: number) => v >= 50 && v < 60 },
    { label: '60-70', test: (v: number) => v >= 60 && v < 70 },
    { label: '70-80', test: (v: number) => v >= 70 && v < 80 },
    { label: '80+', test: (v: number) => v >= 80 },
  ]
  const values = props.stats.fiveStarIntervals
  return ranges.map((r) => ({ label: r.label, count: values.filter(r.test).length }))
})

const hasData = computed(() => props.stats.fiveStarIntervals.length > 0)

const option = computed(() => {
  void appStore.isDark
  const axis = cssVar('--chart-axis')
  const split = cssVar('--chart-split')
  const bar = cssVar('--chart-bar')
  const mark = cssVar('--chart-markline')
  const tipBg = cssVar('--chart-tooltip-bg')
  const tipText = cssVar('--chart-tooltip-text')
  const tipBorder = cssVar('--chart-tooltip-border')
  const data = buckets.value

  return {
    backgroundColor: 'transparent',
    animationDuration: 500,
    tooltip: {
      trigger: 'axis',
      axisPointer: { type: 'shadow' },
      backgroundColor: tipBg,
      borderColor: tipBorder,
      borderWidth: 1,
      textStyle: { color: tipText, fontSize: 12 },
      extraCssText: 'border-radius:8px;box-shadow:0 4px 14px rgba(0,0,0,.18);',
      formatter: (params: unknown) => {
        const list = params as Array<{ axisValue: string; value: number }>
        if (!list?.length) return ''
        return `${list[0].axisValue} 抽<br/><b style="font-size:15px">${list[0].value}</b> 次`
      },
    },
    grid: { left: 34, right: 12, top: 20, bottom: 28 },
    xAxis: {
      type: 'category',
      data: data.map((d) => d.label),
      axisLabel: { color: axis, fontSize: 10, interval: 0 },
      axisLine: { lineStyle: { color: split } },
      axisTick: { show: false },
    },
    yAxis: {
      type: 'value',
      minInterval: 1,
      axisLabel: { color: axis, fontSize: 11 },
      splitLine: { lineStyle: { color: split } },
    },
    series: [
      {
        type: 'bar',
        data: data.map((d) => ({
          value: d.count,
          itemStyle: {
            color: /^\d+$/.test(d.label) && Number(d.label.replace('+', '')) >= 80 ? mark : bar,
            borderRadius: [5, 5, 0, 0],
          },
        })),
        barMaxWidth: 32,
      },
    ],
  }
})
useChart(chartEl, option, computed(() => appStore.isDark))
</script>

<template>
  <div v-if="hasData" ref="chartEl" class="chart-box"></div>
  <div v-else class="chart-empty">暂无五星出货数据</div>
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
