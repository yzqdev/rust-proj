// 统一 IPC 客户端：封装 Tauri invoke，失败抛 Error（调用方用 ElMessage 提示）。
// 命令名与 Rust 端 #[tauri::command] 函数名一一对应。
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import type {
  AppSettings,
  BackupInfo,
  CalendarRangeData,
  DashboardData,
  Doc,
  DocDetail,
  DocSummary,
  DocVersion,
  ExportPayload,
  Folder,
  ImportResult,
  LinkDoc,
  Resource,
  SearchResults,
  Space,
  StorageStats,
  TagInfo,
  Task,
  TaskFilter,
  TaskPriority,
  TaskStatus,
  VersionsInfo
} from '../shared/types'

export type {
  Space,
  Folder,
  DocSummary,
  Doc,
  DocDetail,
  DocVersion,
  LinkDoc,
  TagInfo,
  Task,
  TaskFilter,
  Resource,
  SearchResults,
  DashboardData,
  CalendarRangeData,
  BackupInfo,
  StorageStats,
  AppSettings,
  ExportPayload,
  ImportResult,
  TaskStatus,
  TaskPriority,
  ThemeMode,
  VersionsInfo
} from '../shared/types'

async function unwrap<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  try {
    // Tauri 2 会丢弃值为 undefined 的参数，而 Rust 命令参数是必需的；
    // 只过滤 undefined，保留 null（对应 Option<T> = None）。
    const defined = args
      ? Object.fromEntries(Object.entries(args).filter(([, v]) => v !== undefined))
      : args
    return await invoke<T>(cmd, defined)
  } catch (error) {
    throw new Error(typeof error === 'string' ? error : String(error))
  }
}

export const api = {
  spaces: {
    list: () => unwrap<Space[]>('spaces_list'),
    create: (name: string, icon: string) => unwrap<Space>('spaces_create', { name, icon }),
    rename: (id: number, name: string, icon: string) => unwrap<boolean>('spaces_rename', { id, name, icon }),
    remove: (id: number) => unwrap<boolean>('spaces_remove', { id })
  },
  folders: {
    tree: (spaceId: number) => unwrap<Folder[]>('folders_tree', { spaceId }),
    create: (spaceId: number, parentId: number | null, name: string) =>
      unwrap<Folder>('folders_create', { spaceId, parentId, name }),
    rename: (id: number, name: string) => unwrap<boolean>('folders_rename', { id, name }),
    move: (id: number, parentId: number | null) => unwrap<boolean>('folders_move', { id, parentId }),
    remove: (id: number) => unwrap<boolean>('folders_remove', { id })
  },
  docs: {
    list: (options: { spaceId?: number; folderId?: number | null; favorite?: boolean; search?: string }) =>
      unwrap<DocSummary[]>('docs_list', { options }),
    get: (id: number) => unwrap<DocDetail>('docs_get', { id }),
    create: (spaceId: number, folderId: number | null, title?: string) =>
      unwrap<Doc>('docs_create', { spaceId, folderId, title }),
    save: (id: number, payload: { title: string; content: string }) =>
      unwrap<{ doc: Doc; addedLinks: LinkDoc[]; removedLinkIds: number[] }>('docs_save', { id, payload }),
    move: (id: number, folderId: number | null) => unwrap<boolean>('docs_move', { id, folderId }),
    setFavorite: (id: number, favorite: boolean) => unwrap<boolean>('docs_set_favorite', { id, favorite }),
    setPinned: (id: number, pinned: boolean) => unwrap<boolean>('docs_set_pinned', { id, pinned }),
    remove: (id: number) => unwrap<boolean>('docs_remove', { id }),
    versions: (id: number) => unwrap<DocVersion[]>('docs_versions', { id }),
    restoreVersion: (docId: number, versionId: number) =>
      unwrap<Doc>('docs_restore_version', { docId, versionId }),
    setTags: (id: number, tagIds: number[]) => unwrap<TagInfo[]>('docs_set_tags', { id, tagIds }),
    resolveByTitle: (title: string) => unwrap<DocSummary | null>('docs_resolve_by_title', { title })
  },
  tags: {
    list: () => unwrap<TagInfo[]>('tags_list'),
    create: (name: string, color: string) => unwrap<TagInfo>('tags_create', { name, color }),
    rename: (id: number, name: string, color: string) => unwrap<boolean>('tags_rename', { id, name, color }),
    remove: (id: number) => unwrap<boolean>('tags_remove', { id })
  },
  tasks: {
    list: (filter?: TaskFilter) => unwrap<Task[]>('tasks_list', { filter }),
    create: (payload: { title: string; notes?: string; priority?: TaskPriority; dueDate?: number | null; parentId?: number | null; docId?: number | null }) =>
      unwrap<Task>('tasks_create', { payload }),
    update: (id: number, patch: { title?: string; notes?: string; priority?: TaskPriority; dueDate?: number | null; status?: TaskStatus; docId?: number | null }) =>
      unwrap<Task>('tasks_update', { id, patch }),
    setStatus: (id: number, status: TaskStatus) => unwrap<Task>('tasks_set_status', { id, status }),
    setTags: (id: number, tagIds: number[]) => unwrap<Task>('tasks_set_tags', { id, tagIds }),
    remove: (id: number) => unwrap<boolean>('tasks_remove', { id })
  },
  resources: {
    list: (search?: string) => unwrap<Resource[]>('resources_list', { search }),
    importByDialog: () => unwrap<Resource[]>('resources_import_by_dialog'),
    importPaths: (paths: string[]) => unwrap<Resource[]>('resources_import_paths', { paths }),
    saveBytes: (name: string, mime: string, bytes: Uint8Array) =>
      unwrap<Resource>('resources_save_bytes', { name, mime, bytes }),
    remove: (id: number) => unwrap<boolean>('resources_remove', { id }),
    open: (id: number) => unwrap<boolean>('resources_open', { id }),
    attachDoc: (docId: number, resourceId: number) =>
      unwrap<boolean>('resources_attach_doc', { docId, resourceId }),
    detachDoc: (docId: number, resourceId: number) =>
      unwrap<boolean>('resources_detach_doc', { docId, resourceId }),
    docsOf: (resourceId: number) => unwrap<LinkDoc[]>('resources_docs_of', { resourceId })
  },
  search: {
    global: (query: string) => unwrap<SearchResults>('search_global', { query }),
    history: () => unwrap<string[]>('search_history'),
    addHistory: (query: string) => unwrap<boolean>('search_add_history', { query }),
    clearHistory: () => unwrap<boolean>('search_clear_history')
  },
  dashboard: {
    get: () => unwrap<DashboardData>('dashboard_get')
  },
  calendar: {
    range: (startDay: number, endDay: number) => unwrap<CalendarRangeData>('calendar_range', { startDay, endDay })
  },
  backup: {
    create: () => unwrap<{ name: string }>('backup_create'),
    list: () => unwrap<BackupInfo[]>('backup_list'),
    remove: (name: string) => unwrap<boolean>('backup_remove', { name }),
    restore: (name: string) => unwrap<boolean>('backup_restore', { name })
  },
  data: {
    exportJSON: () => unwrap<{ filePath: string | null; payload?: ExportPayload }>('data_export_json'),
    importJSON: () => unwrap<ImportResult | null>('data_import_json')
  },
  storage: {
    stats: () => unwrap<StorageStats>('storage_stats')
  },
  settings: {
    get: () => unwrap<AppSettings>('settings_get'),
    set: (patch: Partial<AppSettings>) => unwrap<AppSettings>('settings_set', { patch })
  },
  app: {
    versions: () => unwrap<VersionsInfo>('app_versions'),
    openDataFolder: () => unwrap<boolean>('app_open_data_folder'),
    quit: () => unwrap<boolean>('app_quit'),
    setZoomFactor: (factor: number) => unwrap<boolean>('app_set_zoom_factor', { factor })
  },
  onMenuAction: (callback: (action: string, payload?: string) => void): (() => void) => {
    let unlisten: (() => void) | null = null
    void listen<string>('menu:action', (event) => callback(event.payload)).then((fn) => {
      unlisten = fn
    })
    return () => unlisten?.()
  }
}

/** 页面内跨组件动作总线（菜单动作、链接跳转等）。 */
export function emitAction(detail: string, payload?: unknown): void {
  window.dispatchEvent(new CustomEvent('inknote:action', { detail: { detail, payload } }))
}

export function onAction(detail: string, handler: (payload?: unknown) => void): () => void {
  const listener = (event: Event): void => {
    const e = event as CustomEvent<{ detail: string; payload?: unknown }>
    if (e.detail.detail === detail) handler(e.detail.payload)
  }
  window.addEventListener('inknote:action', listener)
  return () => window.removeEventListener('inknote:action', listener)
}
