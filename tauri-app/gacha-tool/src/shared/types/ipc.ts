import type { AppConfig } from './config'
import type {
  GachaStatistics,
  GachaUrlEntry,
  PagedResult,
  RecordQuery,
  UidSummary,
  WwgfData,
  GachaRecordRow,
} from './gacha'
import type {
  AuthSessionInfo,
  AccountSummary,
  NormalizedGacha,
  YhRecordQuery,
  YhPagedResult,
} from './tajiduo'

/** 应用信息 */
export interface AppInfo {
  version: string
  electronVersion: string
  chromiumVersion: string
  nodeVersion: string
  name: string
  dataPath: string
  isDev: boolean
}

/** 进度事件 */
export interface ProgressPayload {
  taskId: string
  title: string
  detail: string
  current: number
  total: number
  percent: number
  completed?: boolean
  cancelled?: boolean
}

/** 全局通知事件 */
export interface NotificationPayload {
  id?: string
  type: 'success' | 'info' | 'warning' | 'error'
  title: string
  message: string
  duration?: number
  actionText?: string
  actionId?: string
}

/** 等待遮罩事件 */
export interface WaitPayload {
  visible: boolean
  title?: string
  subtitle?: string
  percent?: number
  cancellable?: boolean
  taskId?: string
}

/** IPC 契约：键为通道名，值为请求/响应类型 */
export interface IpcContracts {
  'app:getInfo': { request: void; response: AppInfo }
  'app:quit': { request: void; response: void }
  'app:openExternal': { request: { url: string }; response: void }
  'app:setTheme': { request: { theme: number }; response: void }

  'config:get': { request: void; response: AppConfig }
  'config:set': { request: { key: string; value: string }; response: AppConfig }
  'config:setMany': { request: Partial<AppConfig>; response: AppConfig }
  'config:reset': { request: void; response: AppConfig }

  'kuro:signIn': {
    request: void
    response: {
      success: boolean
      message: string
      roleName: string
      encourageMsg: string
      generalMsg: string
      alreadyDone: boolean
    }
  }

  'window:minimize': { request: void; response: void }
  'window:toggleMaximize': { request: void; response: boolean }
  'window:close': { request: void; response: void }
  'window:isMaximized': { request: void; response: boolean }
  'window:setAlwaysOnTop': { request: { value: boolean }; response: void }
  'window:openGachaWeb': { request: { url: string }; response: void }

  'gacha:listUids': { request: void; response: UidSummary[] }
  'gacha:parseUrls': { request: void; response: GachaUrlEntry[] }
  'gacha:saveUrl': { request: { uid: string; entry: GachaUrlEntry }; response: void }
  'gacha:deleteUrl': { request: { uid: string }; response: void }
  'gacha:copyUrl': { request: { uid: string }; response: string }
  'gacha:fetch': { request: { uid: string; force?: boolean }; response: { count: number } }
  'gacha:cancelFetch': { request: void; response: void }
  'gacha:getStats': { request: { uid: string; cardPoolId: number }; response: GachaStatistics }
  'gacha:importWwgf': { request: { filePath: string }; response: { uid: string; imported: number; skipped: number } }
  'gacha:exportWwgf': { request: { uid: string; filePath: string }; response: void }
  'gacha:clearRecords': { request: { uid: string; clearLink: boolean }; response: void }
  'gacha:backupDb': { request: void; response: string }
  'gacha:listBackups': { request: void; response: string[] }
  'gacha:restoreDb': { request: { filePath: string }; response: void }
  'gacha:checkDb': { request: void; response: { ok: boolean; message: string } }

  // 异环（塔吉多接口）
  'yh:pendingAuth': { request: void; response: AuthSessionInfo | null }
  'yh:sendCode': { request: { phone: string; force?: boolean }; response: AuthSessionInfo }
  'yh:login': { request: { sessionId: string; code: string }; response: AccountSummary }
  'yh:listAccounts': { request: void; response: AccountSummary[] }
  'yh:removeAccount': { request: { id: string }; response: void }
  'yh:refresh': { request: { accountId: string }; response: NormalizedGacha }
  'yh:loadLocal': { request: { accountId: string }; response: NormalizedGacha | null }
  'yh:importSeed': { request: { accountId: string; filePath: string }; response: { added: number } }
  'yh:queryRecords': { request: YhRecordQuery; response: YhPagedResult }
  'yh:updateRecord': { request: { drawKey: string; patch: { name?: string; draws?: number; time?: string } }; response: void }
  'yh:deleteRecord': { request: { drawKey: string }; response: void }
  'yh:exportCsv': { request: { query: YhRecordQuery; filePath: string }; response: number }

  'records:query': { request: RecordQuery; response: PagedResult<GachaRecordRow> }
  'records:create': { request: GachaRecordRow; response: GachaRecordRow }
  'records:update': { request: GachaRecordRow; response: GachaRecordRow }
  'records:delete': { request: { id: string }; response: void }
  'records:exportCsv': { request: { filePath: string; query: RecordQuery }; response: void }

  'home:getPosts': { request: { category: 'activity' | 'news' | 'notice'; refresh?: boolean }; response: HomePost[] }
  'home:getBanners': { request: { refresh?: boolean }; response: HomeBanner[] }
  'home:getBackground': { request: { refresh?: boolean }; response: string | null }
  'home:getVideo': { request: void; response: { src: string; cached: boolean } }
  'home:selectGamePath': { request: void; response: string | null }
  'home:checkGamePath': { request: { path: string }; response: { valid: boolean; message: string } }

  'logs:list': { request: void; response: Array<{ date: string; fileName: string; size: number }> }
  'logs:read': { request: { fileName: string }; response: string }
  'logs:clear': { request: void; response: void }
  'logs:openDirectory': { request: void; response: void }

  'sql:initDemo': { request: void; response: void }
  'sql:resetDemo': { request: void; response: void }
  'sql:execute': { request: { sql: string; params?: unknown[] }; response: SqlResult }

  'fs:openFile': { request: { title: string; filters?: Array<{ name: string; extensions: string[] }> }; response: string | null }
  'fs:saveFile': { request: { title: string; defaultName?: string; filters?: Array<{ name: string; extensions: string[] }> }; response: string | null }
  'fs:openPath': { request: { target: string }; response: void }
  'fs:openDataDir': { request: void; response: string }

  'system:clipboardWrite': { request: { text: string }; response: void }
  'system:clipboardRead': { request: void; response: string }
  'system:showNotification': { request: { title: string; body: string }; response: boolean }
  'system:setStartOnLogin': { request: { enabled: boolean }; response: void }
  'system:getTheme': { request: void; response: 'light' | 'dark' | 'system' }
  'system:writeLog': { request: { level: 'info' | 'warn' | 'error'; message: string; scope?: string }; response: void }

  'debug:fontStatus': { request: void; response: boolean }
  'debug:openFontSettings': { request: void; response: void }
  'debug:backupData': { request: void; response: string }
  'debug:restoreData': { request: { filePath: string }; response: void }
  'debug:clearData': { request: void; response: void }
  'debug:paths': { request: void; response: { config: string; database: string; root: string } }

  'updater:check': { request: void; response: UpdateInfo | null }
  'updater:download': { request: { url: string }; response: string }
  'updater:install': { request: { filePath: string }; response: void }
}

export interface HomePost {
  content: string
  jumpUrl: string
  time: string
  coverUrl: string | null
}

export interface HomeBanner {
  title: string
  coverUrl: string
  jumpUrl: string
}

export interface SqlResult {
  columns: string[]
  rows: Array<Record<string, unknown>>
  changes: number
  elapsedMs: number
  error: string | null
}

export interface UpdateInfo {
  version: string
  notes: string
  downloadUrl: string
  publishedAt: string
}

export type IpcChannel = keyof IpcContracts
export type IpcRequest<C extends IpcChannel> = IpcContracts[C]['request']
export type IpcResponse<C extends IpcChannel> = IpcContracts[C]['response']

/** 主进程推送给 Renderer 的事件 */
export interface IpcEvents {
  'event:notification': NotificationPayload
  'event:wait': WaitPayload
  'event:progress': ProgressPayload
  'event:theme': { theme: 'light' | 'dark' }
  'event:log': { level: string; message: string; time: string }
  'event:fileDrop': string[]
}

export type IpcEventChannel = keyof IpcEvents
