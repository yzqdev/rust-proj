export interface GameInfo {
  id: string
  displayName: string
  shortName: string
  installed: boolean
  installPath: string | null
  version: string | null
  accent: string
  glyph: string
  capabilities: string[]
}

export interface PlaySession {
  id: string
  gameId: string
  startedAt: string
  endedAt: string | null
  durationSeconds: number
}

export interface AppSettings {
  language: string
  theme: string
  backgroundBlur: boolean
  closeAction: string
  windowWidth: number
  windowHeight: number
}

export interface GachaRecord {
  id: string
  gameId: string
  accountId: string | null
  gachaType: string
  itemId: string | null
  itemName: string
  rarity: number | null
  time: string
  source: 'real' | 'mock'
}

export interface ScreenshotItem {
  path: string
  fileName: string
  gameId: string | null
  createdAt: string | null
  isFavorite: boolean
  url: string
}

export interface ScreenshotEntry {
  path: string
  fileName: string
  createdAt: string | null
  size: number
}

export type FeatureStatus = 'implemented' | 'partial' | 'placeholder' | 'unstarted'
