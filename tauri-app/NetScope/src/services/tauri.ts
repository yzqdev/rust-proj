import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  AppErrorPayload, AppSettings, Device, HostDiscoveredEvent, NetworkInterfaceInfo,
  PortInfo, PortPreset, ScanConfig, ScanDiff, ScanHistoryRecord, ScanState,
  ScanStateEvent, ScanStatistics, ScanSummary, ScanTemplate, StatisticsEvent, TargetPreview,
} from '@/types';

export class TauriServiceError extends Error {
  constructor(public readonly payload: AppErrorPayload) {
    super(payload.message);
    this.name = 'TauriServiceError';
  }
}

async function call<T>(command: string, args: Record<string, unknown> = {}): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    if (error && typeof error === 'object' && 'code' in error && 'message' in error) {
      throw new TauriServiceError(error as AppErrorPayload);
    }
    throw new TauriServiceError({ code: 'UNKNOWN', message: String(error) });
  }
}

export const api = {
  listInterfaces: () => call<NetworkInterfaceInfo[]>('list_interfaces'),
  isAdmin: () => call<boolean>('is_admin'),
  appDataDir: () => call<string>('app_data_dir'),
  readTargetFile: (path: string) => call<string>('read_target_file', { path }),

  analyzeTarget: (target: string, maxTargets: number) =>
    call<TargetPreview>('analyze_target', { target, maxTargets }),
  parsePorts: (input: string) => call<number[]>('parse_ports', { input }),
  portPresets: () => call<PortPreset[]>('port_presets'),

  startScan: (config: ScanConfig) => call<string>('scan_start', { config }),
  pauseScan: (id: string) => call<void>('scan_pause', { id }),
  resumeScan: (id: string) => call<void>('scan_resume', { id }),
  cancelScan: (id: string) => call<void>('scan_cancel', { id }),
  scanStatus: (id: string) => call<{ summary: ScanSummary; statistics: ScanStatistics }>('scan_status', { id }),
  scanDevices: (id: string) => call<Device[]>('scan_devices', { id }),
  latestTask: () => call<string | null>('latest_task'),

  scanPorts: (ip: string, ports: number[], timeoutMs: number, serviceDetection: boolean) =>
    call<PortInfo[]>('scan_ports', {
      ip, ports, timeoutMs, serviceDetection,
    }),

  getSettings: () => call<AppSettings>('get_settings'),
  saveSettings: (settings: AppSettings) => call<void>('save_settings', { settings }),

  listHistory: (limit = 200) => call<ScanHistoryRecord[]>('list_history', { limit }),
  getHistory: (id: string) => call<ScanHistoryRecord | null>('get_history', { id }),
  historyDevices: (id: string) => call<Device[]>('history_devices', { id }),
  deleteHistory: (id: string) => call<void>('delete_history', { id }),
  compareHistory: (a: string, b: string) => call<ScanDiff>('compare_history', { a, b }),
  saveScanHistory: (record: ScanHistoryRecord, devices: Device[]) =>
    call<void>('save_scan_history', { record, devices }),

  setFavorite: (ip: string, mac: string | null, hostname: string | null, favorite: boolean) =>
    call<void>('set_favorite', { ip, mac, hostname, favorite }),
  listFavorites: () => call<string[]>('list_favorites'),
  setNote: (ip: string, note: string) => call<void>('set_note', { ip, note }),
  getNote: (ip: string) => call<string | null>('get_note', { ip }),

  saveTemplate: (template: ScanTemplate) => call<void>('save_template', { template }),
  listTemplates: () => call<ScanTemplate[]>('list_templates'),
  deleteTemplate: (id: string) => call<void>('delete_template', { id }),

  importOui: (path: string) => call<number>('import_oui', { path }),
  exportDevices: (devices: Device[], format: string, fields: string[], path: string) =>
    call<void>('export_devices', { request: { devices, format, fields, path } }),
  exportFields: () => call<Array<{ key: string; label: string }>>('export_fields'),
};

export function listenScanEvents(handlers: {
  onStarted?: (e: ScanStateEvent) => void;
  onHosts?: (e: HostDiscoveredEvent) => void;
  onStats?: (e: StatisticsEvent) => void;
  onState?: (state: ScanState, e: ScanStateEvent) => void;
  onError?: (e: ScanStateEvent) => void;
}): Promise<UnlistenFn[]> {
  return Promise.all([
    listen<ScanStateEvent>('scan:started', (e) => handlers.onStarted?.(e.payload)),
    listen<HostDiscoveredEvent>('scan:host-discovered', (e) => handlers.onHosts?.(e.payload)),
    listen<StatisticsEvent>('scan:statistics', (e) => handlers.onStats?.(e.payload)),
    listen<ScanStateEvent>('scan:paused', (e) => handlers.onState?.('paused', e.payload)),
    listen<ScanStateEvent>('scan:resumed', (e) => handlers.onState?.('running', e.payload)),
    listen<ScanStateEvent>('scan:completed', (e) => handlers.onState?.('completed', e.payload)),
    listen<ScanStateEvent>('scan:cancelled', (e) => handlers.onState?.('cancelled', e.payload)),
    listen<ScanStateEvent>('scan:error', (e) => { handlers.onError?.(e.payload); handlers.onState?.('failed', e.payload); }),
  ]);
}
