import { defineStore } from 'pinia'
import { ref } from 'vue'
import { api } from '@/types/ipc'
import type { AppSettings, GameInfo } from '@/types/models'

const isTauri = () => typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window

const fallbackGames: GameInfo[] = [
  {
    id: 'hk4e_cn',
    displayName: '原神',
    shortName: 'Genshin',
    installed: true,
    installPath: null,
    version: '5.5.0',
    accent: '#d6b896',
    glyph: '原',
    capabilities: ['launcher', 'gameSettings', 'screenshot', 'gacha', 'records', 'selfQuery', 'beyondGacha'],
  },
  {
    id: 'hkrpg_cn',
    displayName: '崩坏：星穹铁道',
    shortName: 'Star Rail',
    installed: true,
    installPath: null,
    version: '3.2.0',
    accent: '#86b8d8',
    glyph: '星',
    capabilities: ['launcher', 'gameSettings', 'screenshot', 'gacha', 'records', 'selfQuery'],
  },
  {
    id: 'nap_cn',
    displayName: '绝区零',
    shortName: 'ZZZ',
    installed: true,
    installPath: null,
    version: '1.7.0',
    accent: '#d4d66f',
    glyph: '绝',
    capabilities: ['launcher', 'gameSettings', 'screenshot', 'gacha', 'records', 'selfQuery'],
  },
  {
    id: 'bh3_cn',
    displayName: '崩坏3',
    shortName: 'Honkai 3',
    installed: false,
    installPath: null,
    version: null,
    accent: '#c88fa8',
    glyph: '崩',
    capabilities: ['launcher', 'gameSettings', 'screenshot', 'records'],
  },
]

export const useAppStore = defineStore('app', () => {
  const games = ref<GameInfo[]>(fallbackGames)
  const currentGameId = ref(fallbackGames[0]!.id)
  const settings = ref<AppSettings>({
    language: 'zh-CN',
    theme: 'dark',
    backgroundBlur: true,
    closeAction: 'ask',
    windowWidth: 1200,
    windowHeight: 720,
  })
  const loading = ref(false)
  const error = ref<string | null>(null)
  const initialized = ref(false)

  const currentGame = () =>
    games.value.find((game) => game.id === currentGameId.value) ?? games.value[0]!

  async function initialize() {
    if (initialized.value) return
    loading.value = true
    error.value = null
    try {
      if (isTauri()) {
        const [remoteGames, remoteSettings] = await Promise.all([
          api.listGames(),
          api.getSettings(),
        ])
        if (remoteGames.length) {
          games.value = remoteGames.map((game, index) => ({
            ...game,
            accent: fallbackGames[index % fallbackGames.length]?.accent ?? '#d6b896',
            glyph: game.shortName.slice(0, 1) || '?',
            capabilities:
              fallbackGames.find((item) => item.id === game.id)?.capabilities ??
              fallbackGames[0]!.capabilities,
          }))
        }
        settings.value = remoteSettings
      }
      initialized.value = true
    } catch (e) {
      error.value = String(e)
      initialized.value = true
    } finally {
      loading.value = false
    }
  }

  async function selectGame(id: string) {
    if (games.value.some((game) => game.id === id)) currentGameId.value = id
  }

  async function updateSetting(key: keyof AppSettings, value: string | boolean | number) {
    settings.value = { ...settings.value, [key]: value } as AppSettings
    if (isTauri()) await api.setSetting(key, String(value))
  }

  async function saveSettingRaw(key: string, value: string | boolean | number) {
    if (isTauri()) await api.setSetting(key, String(value))
  }

  return {
    games,
    currentGameId,
    currentGame,
    settings,
    loading,
    error,
    initialized,
    initialize,
    selectGame,
    updateSetting,
    saveSettingRaw,
  }
})
