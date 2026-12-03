import { computed, reactive, toRefs, watch } from 'vue'
import { defineStore } from 'pinia'
import { api } from '../api'
import type { AppSettings, ThemeMode, VersionsInfo } from '../shared/types'

interface AppState {
  settings: AppSettings | null
  versions: VersionsInfo | null
  systemDark: boolean
}

export const useAppStore = defineStore('app', () => {
  const state = reactive<AppState>({
    settings: null,
    versions: null,
    systemDark: window.matchMedia('(prefers-color-scheme: dark)').matches
  })

  const resolvedTheme = computed<'light' | 'dark'>(() => {
    if (!state.settings) return 'light'
    if (state.settings.theme === 'system') return state.systemDark ? 'dark' : 'light'
    return state.settings.theme
  })

  async function init(): Promise<void> {
    const media = window.matchMedia('(prefers-color-scheme: dark)')
    media.addEventListener('change', (event) => {
      state.systemDark = event.matches
    })
    try {
      state.settings = await api.settings.get()
      state.versions = await api.app.versions()
    } catch (error) {
      console.error('初始化失败', error)
    }
  }

  async function patchSettings(patch: Partial<AppSettings>): Promise<void> {
    state.settings = await api.settings.set(patch)
  }

  // 主题写到 <html>,同时驱动 Element Plus(.dark)与自定义样式
  watch(resolvedTheme, (theme) => {
    document.documentElement.classList.toggle('dark', theme === 'dark')
    document.documentElement.dataset.theme = theme
  })

  async function setTheme(theme: ThemeMode): Promise<void> {
    await patchSettings({ theme })
  }

  async function quit(): Promise<void> {
    await api.app.quit()
  }

  return { ...toRefs(state), resolvedTheme, init, patchSettings, setTheme, quit }
})
