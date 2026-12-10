import { defineStore } from 'pinia';
import { computed, ref } from 'vue';
import { api, TauriServiceError } from '@/services/tauri';
import type { AppSettings, NetworkInterfaceInfo } from '@/types';

export const useAppStore = defineStore('app', () => {
  const settings = ref<AppSettings>({
    theme: 'system', language: 'zh-CN', default_timeout_ms: 800, default_concurrency: 64,
    default_ports: [21, 22, 25, 53, 80, 110, 139, 143, 443, 445, 3306, 3389, 5432, 6379, 8080, 8443, 27017],
    default_method: 'icmp', resolve_hostname: true, resolve_mac: true,
    service_detection: false, scan_ports: false, large_scan_threshold: 1024,
    public_range_warning: true, auto_save_history: true,
  });
  const interfaces = ref<NetworkInterfaceInfo[]>([]);
  const selectedInterface = ref<string>('');
  const isAdmin = ref(false);
  const dataDir = ref('');
  const loading = ref(false);
  const toasts = ref<Array<{ id: number; type: 'success' | 'warning' | 'error' | 'info'; message: string }>>([]);
  let toastId = 0;

  const activeInterface = computed(() =>
    interfaces.value.find((i) => i.name === selectedInterface.value) ?? null,
  );

  function toast(type: 'success' | 'warning' | 'error' | 'info', message: string) {
    const id = ++toastId;
    toasts.value.push({ id, type, message });
    window.setTimeout(() => dismiss(id), type === 'error' ? 6000 : 3500);
  }

  function dismiss(id: number) {
    toasts.value = toasts.value.filter((t) => t.id !== id);
  }

  function messageOf(error: unknown): string {
    return error instanceof TauriServiceError ? error.message : String(error);
  }

  async function initialize() {
    loading.value = true;
    try {
      const [s, ifs, admin, dir] = await Promise.all([
        api.getSettings(), api.listInterfaces(), api.isAdmin(), api.appDataDir(),
      ]);
      settings.value = s;
      interfaces.value = ifs;
      isAdmin.value = admin;
      dataDir.value = dir;
      const scanIf = ifs.find((i) => i.kind === 'physical' && i.oper_status === 'up' && i.ipv4.length);
      selectedInterface.value = scanIf?.name ?? ifs.find((i) => i.ipv4.length)?.name ?? '';
      applyTheme();
    } catch (error) {
      toast('error', `初始化失败: ${messageOf(error)}`);
    } finally {
      loading.value = false;
    }
  }

  async function refreshInterfaces() {
    try {
      interfaces.value = await api.listInterfaces();
      toast('success', '网络接口已刷新');
    } catch (error) {
      toast('error', messageOf(error));
    }
  }

  function applyTheme() {
    const theme = settings.value.theme;
    const dark = theme === 'dark' || (
      theme === 'system' && window.matchMedia('(prefers-color-scheme: dark)').matches
    );
    document.documentElement.classList.toggle('dark', dark);
  }

  async function updateSettings(patch: Partial<AppSettings>) {
    settings.value = { ...settings.value, ...patch };
    try {
      await api.saveSettings(settings.value);
      applyTheme();
      toast('success', '设置已保存');
    } catch (error) {
      toast('error', `保存失败: ${messageOf(error)}`);
    }
  }

  return {
    settings, interfaces, selectedInterface, activeInterface, isAdmin, dataDir, loading, toasts,
    initialize, refreshInterfaces, applyTheme, updateSettings, toast, dismiss, messageOf,
  };
});
