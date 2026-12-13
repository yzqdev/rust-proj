import { invoke } from '@tauri-apps/api/core'
import type {
  AppSettings,
  GameInfo,
  PlaySession,
  ScreenshotEntry,
} from './models'

export interface DataPaths {
  dataDir: string
  database: string
  screenshotDir: string
}

export const api = {
  listGames: () => invoke<GameInfo[]>('list_games'),
  getSettings: () => invoke<AppSettings>('get_settings'),
  setSetting: (key: string, value: string) =>
    invoke<void>('set_setting', { key, value }),
  listPlaySessions: () => invoke<PlaySession[]>('list_play_sessions'),
  checkGameRunning: (processName: string) =>
    invoke<boolean>('check_game_running', { processName }),
  placeholderInfo: (feature: string) =>
    invoke<string>('placeholder_info', { feature }),
  getDataPaths: () => invoke<DataPaths>('get_data_paths'),
  scanScreenshots: (directory: string) =>
    invoke<ScreenshotEntry[]>('scan_screenshots', { directory }),
  backupDatabase: () => invoke<string>('backup_database'),
  recordPlaySession: (gameId: string, durationSeconds: number) =>
    invoke<PlaySession>('record_play_session', { gameId, durationSeconds }),
}
