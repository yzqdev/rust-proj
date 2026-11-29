/**
 * 数字格式化工具
 * 统一处理 null / undefined / NaN / Infinity，避免 JS 浮点精度暴露到 UI。
 * 注意：抽数等整数指标不要用小数格式化，使用 formatInteger。
 */

const EMPTY = '—'

/** 有效有限数字类型守卫 */
function isValidNumber(value: unknown): value is number {
  return typeof value === 'number' && Number.isFinite(value)
}

/** 百分比：传入的 value 本身已是百分数（如 49.714... -> "49.71%"） */
export function formatPercent(value: number | null | undefined, digits = 2): string {
  if (!isValidNumber(value)) return EMPTY
  return `${value.toFixed(digits)}%`
}

/** 普通小数 */
export function formatDecimal(value: number | null | undefined, digits = 2): string {
  if (!isValidNumber(value)) return EMPTY
  return value.toFixed(digits)
}

/** 抽数等整数（千分位） */
export function formatInteger(value: number | null | undefined): string {
  if (!isValidNumber(value)) return EMPTY
  return Math.round(value).toLocaleString('zh-CN')
}

/** 带单位的抽数小数（如平均值 62.60 抽） */
export function formatDraws(value: number | null | undefined, digits = 2): string {
  if (!isValidNumber(value)) return EMPTY
  return value.toFixed(digits)
}
