/** 与原 config.toml 键一一对应的应用配置 */
export interface AppConfig {
  Config_AutoCheckUpdate: string
  Config_DayNight: string
  Config_GamePath: string
  Config_UpdateService: string
  Config_FirstRun: string
  Config_FirstRunStatus: string
  Config_ConsoleMode: string
  Config_TerminalMode: string
  Config_AdminMode: string
  /** Electron 新增键（原配置不存在时忽略） */
  Config_MinimizeToTray?: string
  Config_StartOnLogin?: string
  Config_Animations?: string
  Config_BackgroundEnabled?: string
  Config_Keyword?: string
}

export const DEFAULT_CONFIG: AppConfig = {
  Config_AutoCheckUpdate: '0',
  Config_DayNight: '2',
  Config_GamePath: 'Null',
  Config_UpdateService: '2',
  Config_FirstRun: '1',
  Config_FirstRunStatus: '0',
  Config_ConsoleMode: '0',
  Config_TerminalMode: '0',
  Config_AdminMode: '0',
  Config_MinimizeToTray: '1',
  Config_StartOnLogin: '0',
  Config_Animations: '1',
  Config_BackgroundEnabled: '1',
}

export type ConfigKey = keyof AppConfig
