import dayjs from 'dayjs'
import relativeTime from 'dayjs/plugin/relativeTime'
import 'dayjs/locale/zh-cn'

dayjs.extend(relativeTime)
dayjs.locale('zh-cn')

export { dayjs }

export function formatRelative(ts: number | null | undefined): string {
  if (!ts) return '—'
  return dayjs(ts).fromNow()
}

export function formatDay(ts: number | null | undefined): string {
  if (!ts) return '—'
  return dayjs(ts).format('YYYY-MM-DD')
}

export function formatFull(ts: number | null | undefined): string {
  if (!ts) return '—'
  return dayjs(ts).format('YYYY-MM-DD HH:mm')
}

export function formatSize(bytes: number): string {
  if (!bytes) return '0 B'
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
  return `${(bytes / 1024 / 1024).toFixed(2)} MB`
}

export const PRIORITY_META: Record<number, { label: string; type: 'info' | 'primary' | 'warning' | 'danger' }> = {
  0: { label: '低', type: 'info' },
  1: { label: '中', type: 'primary' },
  2: { label: '高', type: 'warning' },
  3: { label: '紧急', type: 'danger' }
}
