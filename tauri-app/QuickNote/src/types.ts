export interface NotePage {
  id: string;
  title: string;
  content: string;
  readOnly: boolean;
  pinned: boolean;
  order: number;
  updatedAt: string;
}

export interface RecycleItem {
  id: string;
  title: string;
  content: string;
  deletedAt: string;
}

export interface NotesData {
  pages: NotePage[];
  recycleBin: RecycleItem[];
}

export interface AppSettings {
  hotkeyMods: number;
  hotkeyKey: number;
  startWithWindows: boolean;
  showLineNumbers: boolean;
  wordWrap: boolean;
  opacity: number;
  fontName: string;
  fontSize: number;
  tabShortcuts: Record<string, string>;
  reminderMinutes: number;
  clipboardCollect: boolean;
  quickCopy: boolean;
  triggerCorner: boolean;
  triggerCornerPosition: string;
  triggerCornerSensitivity: number;
  tabPosition: string;
}

export const DEFAULT_SETTINGS: AppSettings = {
  hotkeyMods: 1,
  hotkeyKey: 90,
  startWithWindows: false,
  showLineNumbers: true,
  wordWrap: false,
  opacity: 1,
  fontName: 'Consolas',
  fontSize: 12,
  tabShortcuts: {},
  reminderMinutes: 10,
  clipboardCollect: false,
  quickCopy: false,
  triggerCorner: false,
  triggerCornerPosition: '右下',
  triggerCornerSensitivity: 8,
  tabPosition: 'Top',
};

export interface SearchHit {
  pageId: string;
  pageTitle: string;
  line: number;
  snippet: string;
}

export interface ReminderEntry {
  pageId: string;
  text: string;
  time: string;
  triggered: boolean;
}
