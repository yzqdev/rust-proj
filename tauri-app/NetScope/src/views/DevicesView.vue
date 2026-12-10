<script setup lang="ts">
import { computed, ref } from 'vue';
import { Search, Download, RefreshCw } from 'lucide-vue-next';
import DeviceTable from '@/components/DeviceTable.vue';
import DeviceDetailDrawer from '@/components/DeviceDetailDrawer.vue';
import ExportDialog from '@/components/ExportDialog.vue';
import { api } from '@/services/tauri';
import { useAppStore } from '@/stores/app';
import { useScanStore } from '@/stores/scan';
import type { Device } from '@/types';

const app = useAppStore();
const scan = useScanStore();
const keyword = ref('');
const onlyOnline = ref(false);
const onlyOpenPorts = ref(false);
const onlyFavorites = ref(false);
const exportVisible = ref(false);
const loading = ref(false);

const filtered = computed(() => {
  const kw = keyword.value.trim().toLowerCase();
  return scan.devices.filter((d: Device) => {
    if (onlyOnline.value && d.status !== 'up') return false;
    if (onlyOpenPorts.value && !d.ports.some((p) => p.state === 'open')) return false;
    if (onlyFavorites.value && !d.favorite) return false;
    if (!kw) return true;
    return [d.ip, d.mac, d.hostname, d.mac_vendor, d.os_guess, d.note]
      .some((v) => v?.toLowerCase().includes(kw));
  });
});

async function refresh() {
  if (!scan.taskId) { app.toast('warning', '尚无扫描任务'); return; }
  loading.value = true;
  try { await scan.refresh(); } catch (e) { app.toast('error', app.messageOf(e)); }
  finally { loading.value = false; }
}

async function toggleFavorite(d: Device) {
  try {
    await api.setFavorite(d.ip, d.mac, d.hostname, !d.favorite);
    d.favorite = !d.favorite;
    app.toast('success', d.favorite ? '已收藏' : '已取消收藏');
  } catch (e) { app.toast('error', app.messageOf(e)); }
}
</script>

<template>
  <div class="flex h-full flex-col gap-3">
    <section class="ns-card flex flex-wrap items-center gap-2 p-3">
      <el-input v-model="keyword" placeholder="搜索 IP / MAC / 主机名 / 厂商 / 备注" clearable class="w-72" :prefix-icon="Search" />
      <el-checkbox v-model="onlyOnline">仅在线</el-checkbox>
      <el-checkbox v-model="onlyOpenPorts">仅开放端口</el-checkbox>
      <el-checkbox v-model="onlyFavorites">仅收藏</el-checkbox>
      <div class="flex-1" />
      <el-button size="small" :icon="RefreshCw" :loading="loading" @click="refresh">同步最新结果</el-button>
      <el-button size="small" :icon="Download" :disabled="!filtered.length" @click="exportVisible = true">导出</el-button>
    </section>
    <section class="ns-card">
      <DeviceTable :devices="filtered" :height="520"
        @detail="scan.detailIp = $event.ip"
        @favorite="toggleFavorite"
        @note="scan.detailIp = $event.ip"
        @scan-ports="scan.runPortScan($event.ip, app.settings.default_ports, app.settings.default_timeout_ms, false)" />
    </section>
    <DeviceDetailDrawer :device="scan.selectedDevice" @close="scan.detailIp = null" />
    <ExportDialog v-model:visible="exportVisible" :devices="filtered" />
  </div>
</template>

