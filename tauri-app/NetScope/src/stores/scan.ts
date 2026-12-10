import { defineStore } from 'pinia';
import { computed, ref } from 'vue';
import { api, listenScanEvents } from '@/services/tauri';
import type {
  Device, HostDiscoveredEvent, ScanConfig, ScanHistoryRecord, ScanState, ScanStatistics, ScanSummary,
} from '@/types';
import { useAppStore } from './app';

const emptyStats = (): ScanStatistics => ({
  total: 0, completed: 0, up: 0, down: 0, open_ports: 0, elapsed_ms: 0, hosts_per_second: 0,
});

export const useScanStore = defineStore('scan', () => {
  const app = useAppStore();
  const taskId = ref<string | null>(null);
  const state = ref<ScanState | null>(null);
  const summary = ref<ScanSummary | null>(null);
  const statistics = ref<ScanStatistics>(emptyStats());
  const devices = ref<Device[]>([]);
  const configSnapshot = ref<ScanConfig | null>(null);
  const portResults = ref<Device['ports']>([]);
  const portScanning = ref(false);
  const detailIp = ref<string | null>(null);

  const progress = computed(() => {
    const s = statistics.value;
    return s.total > 0 ? Math.min(100, (s.completed / s.total) * 100) : 0;
  });

  const selectedDevice = computed(() =>
    devices.value.find((d) => d.ip === detailIp.value) ?? null,
  );

  function ipToNumber(ip: string): number {
    return ip.split('.').reduce((acc, part) => acc * 256 + Number(part || 0), 0);
  }

  function mergeDevices(incoming: Device[]) {
    const map = new Map(devices.value.map((d) => [d.ip, d]));
    for (const d of incoming) map.set(d.ip, d);
    devices.value = [...map.values()].sort((a, b) => ipToNumber(a.ip) - ipToNumber(b.ip));
  }

  let listeners: Array<() => void> = [];
  async function ensureEvents() {
    if (listeners.length > 0) return;
    listeners = await listenScanEvents({
      onStarted: (e) => { state.value = e.state; },
      onHosts: (e: HostDiscoveredEvent) => {
        if (e.task_id === taskId.value) mergeDevices(e.devices);
      },
      onStats: (e) => {
        if (e.task_id !== taskId.value) return;
        statistics.value = e.statistics;
        summary.value = {
          ...(summary.value ?? {} as ScanSummary),
          id: e.task_id,
          state: state.value ?? 'running',
          total_hosts: e.statistics.total,
          online_hosts: e.statistics.up,
          open_ports: e.statistics.open_ports,
          duration_ms: e.statistics.elapsed_ms,
        } as ScanSummary;
      },
      onState: (s) => {
        state.value = s;
        if (summary.value) summary.value.state = s;
        if (s === 'completed' || s === 'cancelled' || s === 'failed') {
          void finalize();
        }
      },
      onError: (e) => app.toast('error', e.message ?? '扫描过程发生错误'),
    });
  }

  function detachEvents() {
    listeners.forEach((fn) => fn());
    listeners = [];
  }

  async function start(config: ScanConfig) {
    await ensureEvents();
    const id = await api.startScan(config);
    taskId.value = id;
    state.value = 'running';
    statistics.value = emptyStats();
    devices.value = [];
    configSnapshot.value = { ...config, target: config.target.trim() };
    summary.value = {
      id, name: config.name || config.target, target: config.target, state: 'running',
      started_at: new Date().toISOString(), finished_at: null, duration_ms: 0,
      total_hosts: 0, online_hosts: 0, open_ports: 0,
      config_json: JSON.stringify(config), error: null,
    };
    app.toast('success', `扫描已启动：${config.target}`);
  }

  async function pause() {
    if (!taskId.value) return;
    await api.pauseScan(taskId.value);
  }
  async function resume() {
    if (!taskId.value) return;
    await api.resumeScan(taskId.value);
  }
  async function cancel() {
    if (!taskId.value) return;
    await api.cancelScan(taskId.value);
    app.toast('warning', '扫描已取消');
  }

  async function refresh() {
    if (!taskId.value) return;
    const [status, list] = await Promise.all([
      api.scanStatus(taskId.value), api.scanDevices(taskId.value),
    ]);
    summary.value = status.summary;
    statistics.value = status.statistics;
    state.value = status.summary.state;
    mergeDevices(list);
  }

  async function finalize() {
    if (!taskId.value) return;
    try {
      await refresh();
    } catch { /* 任务可能已 abort */ }
    const s = summary.value;
    if (!s || !configSnapshot.value || !app.settings.auto_save_history) return;
    const record: ScanHistoryRecord = {
      ...s,
      name: s.name || configSnapshot.value.target,
      config_json: JSON.stringify(configSnapshot.value),
      devices_json: JSON.stringify(devices.value),
      created_at: new Date().toISOString(),
    };
    try {
      await api.saveScanHistory(record, devices.value);
    } catch (e) {
      app.toast('warning', `历史保存失败: ${app.messageOf(e)}`);
    }
  }

  async function runPortScan(ip: string, ports: number[], timeout: number, detect: boolean) {
    portScanning.value = true;
    portResults.value = [];
    try {
      portResults.value = await api.scanPorts(ip, ports, timeout, detect);
      app.toast('success', `端口扫描完成：${ip}，${ports.length} 个端口`);
    } catch (e) {
      app.toast('error', app.messageOf(e));
    } finally {
      portScanning.value = false;
    }
  }

  return {
    taskId, state, summary, statistics, devices, progress, selectedDevice, detailIp,
    configSnapshot, portResults, portScanning,
    start, pause, resume, cancel, refresh, ensureEvents, detachEvents, mergeDevices, runPortScan,
  };
});
