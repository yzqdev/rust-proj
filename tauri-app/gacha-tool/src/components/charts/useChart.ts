/** 轻量 ECharts 封装：初始化 / 自动 resize / option 更新 / 主题切换重绘 */
import { onMounted, onUnmounted, watch, type Ref } from 'vue'
import * as echarts from 'echarts/core'

export function useChart(el: Ref<HTMLElement | null>, option: Ref<Record<string, unknown>>, isDark: Ref<boolean>) {
  let chart: echarts.ECharts | null = null
  const render = (): void => {
    if (chart && el.value) chart.setOption(option.value as never, true)
  }
  const resize = (): void => { chart?.resize() }

  onMounted(() => {
    if (el.value) chart = echarts.init(el.value)
    render()
    window.addEventListener('resize', resize)
  })
  onUnmounted(() => {
    window.removeEventListener('resize', resize)
    chart?.dispose()
    chart = null
  })
  watch(option, render, { deep: true })
  watch(isDark, () => { render() })
}
