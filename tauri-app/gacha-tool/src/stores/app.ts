import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { invoke, onEvent } from '../services/api'
import type { AppConfig } from '../shared/types/config'
import type { AppInfo, NotificationPayload, WaitPayload } from '../shared/types/ipc'

export interface UiNotification extends NotificationPayload {
  id: string
}

export const useAppStore = defineStore('app', () => {
  const config = ref<AppConfig | null>(null)
  const appInfo = ref<AppInfo | null>(null)
  const notifications = ref<UiNotification[]>([])
  const wait = ref<WaitPayload>({ visible: false })
  const initialized = ref(false)
  const lastNotifyAt = new Map<string, number>()

  /** 当前是否深色主题（供图表等 JS 侧读取 CSS 变量时作为响应式依赖） */
  const isDark = ref(false)
  /** 是否降低动态效果（系统偏好或 Config_Animations=0） */
  const reduceMotion = ref(false)

  const isFirstRun = computed(() => config.value?.Config_FirstRun !== '0')
  const currentUid = computed(() => config.value?.Config_Keyword ?? '')

  function applyThemeSource(source: string): void {
    const dark = source === 'dark'
      || (source === 'system' && window.matchMedia('(prefers-color-scheme: dark)').matches)
    isDark.value = dark
    document.documentElement.classList.toggle('dark', dark)
  }

  function syncMotionPreference(): void {
    const animationsOff = config.value?.Config_Animations === '0'
    const systemReduce = window.matchMedia('(prefers-reduced-motion: reduce)').matches
    reduceMotion.value = animationsOff || systemReduce
    document.documentElement.classList.toggle('reduce-motion', reduceMotion.value)
  }

  function dismiss(id: string): void {
    notifications.value = notifications.value.filter((n) => n.id !== id)
  }

  function pushNotification(payload: NotificationPayload): void {
    const now = Date.now()
    const key = `${payload.type}:${payload.title}:${payload.message}`
    const last = lastNotifyAt.get(key) ?? 0
    if (now - last < 50) return
    lastNotifyAt.set(key, now)
    const id = payload.id ?? `n-${now}-${Math.random().toString(36).slice(2, 7)}`
    notifications.value.push({ ...payload, id })
    const duration = payload.duration ?? 4500
    if (duration > 0) window.setTimeout(() => dismiss(id), duration)
  }

  async function init(): Promise<void> {
    if (initialized.value) return
    config.value = await invoke('config:get')
    appInfo.value = await invoke('app:getInfo')
    const theme = await invoke('system:getTheme')
    applyThemeSource(theme)
    syncMotionPreference()
    window.matchMedia('(prefers-reduced-motion: reduce)').addEventListener('change', syncMotionPreference)
    onEvent('event:theme', ({ theme: next }) => applyThemeSource(next))
    onEvent('event:notification', (payload) => pushNotification(payload))
    onEvent('event:wait', (payload) => { wait.value = payload })
    initialized.value = true
  }

  async function refreshConfig(): Promise<void> {
    config.value = await invoke('config:get')
  }

  async function setConfig(key: string, value: string): Promise<void> {
    config.value = await invoke('config:set', { key, value })
    if (key === 'Config_Animations') syncMotionPreference()
  }

  async function setConfigMany(partial: Partial<AppConfig>): Promise<void> {
    config.value = await invoke('config:setMany', partial)
    if ('Config_Animations' in partial) syncMotionPreference()
  }

  async function setTheme(theme: number): Promise<void> {
    await setConfig('Config_DayNight', String(theme))
    await invoke('app:setTheme', { theme })
    applyThemeSource(theme === 1 ? 'light' : theme === 2 ? 'dark' : 'system')
  }

  function setWait(payload: WaitPayload): void {
    wait.value = payload
  }

  return {
    config, appInfo, notifications, wait, initialized, isDark, reduceMotion,
    isFirstRun, currentUid,
    init, refreshConfig, setConfig, setConfigMany, setTheme,
    pushNotification, dismiss, setWait,
  }
})
