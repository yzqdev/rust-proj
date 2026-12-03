// ============================================================
// InkNote IPC 类型契约:主进程 / preload / 渲染进程共用。
// 所有 invoke 返回 InvokeResult<T>,由 preload 侧统一解包。
// ============================================================

export type InvokeResult<T> = { ok: true; data: T } | { ok: false; message: string }

export type TaskStatus = 'todo' | 'doing' | 'done'
export type TaskPriority = 0 | 1 | 2 | 3

export interface Space {
  id: number
  name: string
  icon: string
  createdAt: number
}

export interface Folder {
  id: number
  spaceId: number
  parentId: number | null
  name: string
  sortOrder: number
  createdAt: number
}

export interface TagInfo {
  id: number
  name: string
  color: string
}

export interface DocSummary {
  id: number
  spaceId: number
  folderId: number | null
  title: string
  favorite: boolean
  pinned: boolean
  createdAt: number
  updatedAt: number
  tags?: TagInfo[]
}

export interface Doc extends DocSummary {
  content: string
}

export interface DocVersion {
  id: number
  docId: number
  title: string
  content: string
  createdAt: number
}

export interface LinkDoc {
  id: number
  title: string
  spaceId: number
}

export interface DocDetail extends Doc {
  tags: TagInfo[]
  outgoingLinks: LinkDoc[]
  backlinks: LinkDoc[]
}

export interface Task {
  id: number
  title: string
  notes: string
  status: TaskStatus
  priority: TaskPriority
  dueDate: number | null
  parentId: number | null
  docId: number | null
  createdAt: number
  updatedAt: number
  completedAt: number | null
  tags: TagInfo[]
  children: Task[]
}

export interface TaskFilter {
  status?: TaskStatus
  priority?: TaskPriority
  tagId?: number
  dueScope?: 'today' | 'week' | 'overdue' | 'none'
  search?: string
}

export interface Resource {
  id: number
  name: string
  relPath: string
  mime: string
  size: number
  kind: 'image' | 'file'
  createdAt: number
  docCount?: number
}

export interface SaveDocResult {
  doc: Doc
  addedLinks: LinkDoc[]
  removedLinkIds: number[]
}

export interface SearchHit {
  id: number
  title: string
  excerpt: string
  updatedAt: number
}

export interface SearchResults {
  docs: SearchHit[]
  tasks: Task[]
  tags: TagInfo[]
}

export interface DashboardStats {
  docs: number
  tasks: number
  doneTasks: number
  resources: number
  spaces: number
}

export interface DashboardData {
  stats: DashboardStats
  recentDocs: DocSummary[]
  favoriteDocs: DocSummary[]
  todayTasks: Task[]
  upcomingTasks: Task[]
  recentDone: Task[]
}

export interface CalendarRangeData {
  tasks: Task[]
  notes: DocSummary[]
}

export interface BackupInfo {
  name: string
  createdAt: number
  size: number
}

export interface StorageStats {
  dbSize: number
  attachmentsSize: number
  backupsSize: number
  integrity: string
}

export type ThemeMode = 'light' | 'dark' | 'system'

export interface WindowBounds {
  x: number | undefined
  y: number | undefined
  width: number
  height: number
  isMaximized: boolean
}

export interface AppSettings {
  theme: ThemeMode
  editorFontSize: number
  autosaveIntervalMs: number
  autoBackup: boolean
  backupKeep: number
  minimizeToTray: boolean
  rememberWindow: boolean
  windowBounds: WindowBounds | null
}

export interface VersionsInfo {
  app: string
  tauri: string
  webview: string
  rust: string
}

export interface ExportPayload {
  app: 'inknote'
  version: number
  exportedAt: string
  spaces: Space[]
  folders: Folder[]
  docs: Array<DocSummary & { content: string; tagNames: string[] }>
  tasks: Array<Omit<Task, 'tags' | 'children'> & { tagNames: string[] }>
  tags: TagInfo[]
}

export interface ImportResult {
  docs: number
  tasks: number
  spaces: number
  folders: number
  tags: number
  skipped: number
}

export interface BackupResult {
  name: string
}

// ---------------- API 接口 ----------------

export interface Api {
  spaces: {
    list(): Promise<InvokeResult<Space[]>>
    create(name: string, icon: string): Promise<InvokeResult<Space>>
    rename(id: number, name: string, icon: string): Promise<InvokeResult<boolean>>
    remove(id: number): Promise<InvokeResult<boolean>>
  }
  folders: {
    tree(spaceId: number): Promise<InvokeResult<Folder[]>>
    create(spaceId: number, parentId: number | null, name: string): Promise<InvokeResult<Folder>>
    rename(id: number, name: string): Promise<InvokeResult<boolean>>
    move(id: number, parentId: number | null): Promise<InvokeResult<boolean>>
    remove(id: number): Promise<InvokeResult<boolean>>
  }
  docs: {
    list(options: { spaceId?: number; folderId?: number | null; favorite?: boolean; search?: string }): Promise<InvokeResult<DocSummary[]>>
    get(id: number): Promise<InvokeResult<DocDetail>>
    create(spaceId: number, folderId: number | null, title?: string): Promise<InvokeResult<Doc>>
    save(id: number, payload: { title: string; content: string }): Promise<InvokeResult<SaveDocResult>>
    move(id: number, folderId: number | null): Promise<InvokeResult<boolean>>
    setFavorite(id: number, favorite: boolean): Promise<InvokeResult<boolean>>
    setPinned(id: number, pinned: boolean): Promise<InvokeResult<boolean>>
    remove(id: number): Promise<InvokeResult<boolean>>
    versions(id: number): Promise<InvokeResult<DocVersion[]>>
    restoreVersion(docId: number, versionId: number): Promise<InvokeResult<Doc>>
    setTags(id: number, tagIds: number[]): Promise<InvokeResult<TagInfo[]>>
    resolveByTitle(title: string): Promise<InvokeResult<DocSummary | null>>
  }
  tags: {
    list(): Promise<InvokeResult<TagInfo[]>>
    create(name: string, color: string): Promise<InvokeResult<TagInfo>>
    rename(id: number, name: string, color: string): Promise<InvokeResult<boolean>>
    remove(id: number): Promise<InvokeResult<boolean>>
  }
  tasks: {
    list(filter?: TaskFilter): Promise<InvokeResult<Task[]>>
    create(payload: { title: string; notes?: string; priority?: TaskPriority; dueDate?: number | null; parentId?: number | null; docId?: number | null }): Promise<InvokeResult<Task>>
    update(id: number, patch: { title?: string; notes?: string; priority?: TaskPriority; dueDate?: number | null; status?: TaskStatus; docId?: number | null }): Promise<InvokeResult<Task>>
    setStatus(id: number, status: TaskStatus): Promise<InvokeResult<Task>>
    setTags(id: number, tagIds: number[]): Promise<InvokeResult<TagInfo[]>>
    remove(id: number): Promise<InvokeResult<boolean>>
  }
  resources: {
    list(search?: string): Promise<InvokeResult<Resource[]>>
    importByDialog(): Promise<InvokeResult<Resource[]>>
    importPaths(paths: string[]): Promise<InvokeResult<Resource[]>>
    saveBytes(name: string, mime: string, bytes: Uint8Array): Promise<InvokeResult<Resource>>
    remove(id: number): Promise<InvokeResult<boolean>>
    open(id: number): Promise<InvokeResult<boolean>>
    attachDoc(docId: number, resourceId: number): Promise<InvokeResult<boolean>>
    detachDoc(docId: number, resourceId: number): Promise<InvokeResult<boolean>>
    docsOf(resourceId: number): Promise<InvokeResult<LinkDoc[]>>
  }
  search: {
    global(query: string): Promise<InvokeResult<SearchResults>>
    history(): Promise<InvokeResult<string[]>>
    addHistory(query: string): Promise<InvokeResult<boolean>>
    clearHistory(): Promise<InvokeResult<boolean>>
  }
  dashboard: {
    get(): Promise<InvokeResult<DashboardData>>
  }
  calendar: {
    range(startDay: number, endDay: number): Promise<InvokeResult<CalendarRangeData>>
  }
  backup: {
    create(): Promise<InvokeResult<BackupResult>>
    list(): Promise<InvokeResult<BackupInfo[]>>
    remove(name: string): Promise<InvokeResult<boolean>>
    restore(name: string): Promise<InvokeResult<boolean>>
  }
  data: {
    exportJSON(): Promise<InvokeResult<{ filePath: string | null; payload?: ExportPayload }>>
    importJSON(): Promise<InvokeResult<ImportResult | null>>
  }
  storage: {
    stats(): Promise<InvokeResult<StorageStats>>
  }
  settings: {
    get(): Promise<InvokeResult<AppSettings>>
    set(patch: Partial<AppSettings>): Promise<InvokeResult<AppSettings>>
  }
  app: {
    versions(): Promise<InvokeResult<VersionsInfo>>
    openDataFolder(): Promise<InvokeResult<boolean>>
    quit(): Promise<InvokeResult<boolean>>
    setZoomFactor(factor: number): Promise<InvokeResult<boolean>>
  }
  menu: {
    onAction(callback: (action: string, payload?: string) => void): () => void
  }
}
