import { invoke } from '@tauri-apps/api/core';
import type { AppSettings, NotesData, ReminderEntry, SearchHit } from './types';

export const api = {
  loadData: () => invoke<NotesData>('load_data'),
  saveData: (data: NotesData) => invoke<void>('save_data', { data }),
  loadSettings: () => invoke<AppSettings>('load_settings'),
  saveSettings: (settings: AppSettings) => invoke<void>('save_settings', { settings }),
  exportAll: (data: NotesData) => invoke<string>('export_all', { data }),
  searchPages: (term: string, data: NotesData) => invoke<SearchHit[]>('search_pages', { term, data }),
  evaluate: (expr: string) => invoke<string>('evaluate', { expr }),
  processText: (text: string, op: string) => invoke<string>('process_text', { text, op }),
  upcomingReminders: () => invoke<ReminderEntry[]>('upcoming_reminders'),
  insertReminderText: (minutes: number) => invoke<string>('insert_reminder_text', { minutes }),
  setAutostart: (enabled: boolean) => invoke<void>('set_autostart', { enabled }),
  setGlobalHotkey: (mods: number, key: number) => invoke<string>('set_global_hotkey', { mods, key }),
  stopHotkey: () => invoke<void>('stop_hotkey'),
  appDataDir: () => invoke<string>('app_data_dir'),
  exitApp: () => invoke<void>('exit_app'),
  toggleWindow: () => invoke<void>('toggle_window'),
  showWindow: () => invoke<void>('show_window'),
  hideWindow: () => invoke<void>('hide_window'),
};
