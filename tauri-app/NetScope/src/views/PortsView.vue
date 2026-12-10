<script setup lang="ts">
import { computed, ref } from 'vue';
import { ScanLine } from 'lucide-vue-next';
import { api } from '@/services/tauri';
import { useAppStore } from '@/stores/app';
import { useScanStore } from '@/stores/scan';
import type { PortPreset, PortInfo } from '@/types';

const app = useAppStore();
const scan = useScanStore();
const ip = ref('127.0.0.1');
const portText = ref(app.settings.default_ports.join(','));
const serviceDetection = ref(app.settings.service_detection);
const timeoutMs = ref(app.settings.default_timeout_ms);
const presets = ref<PortPreset[]>([]);
const filter = ref<'all' | 'open' | 'closed' | 'unknown'>('all');

api.portPresets().then((p) => { presets.value = p; }).catch(() => {});

async function run() {
  await scan.runPortScan(ip.value, await api.parsePorts(portText.value), timeoutMs.value, serviceDetection.value);
}

const rows = computed<PortInfo[]>(() => {
  if (filter.value === 'all') return scan.portResults;
  return scan.portResults.filter((p) => p.state === filter.value);
});

const stateType = (s: PortInfo['state']) => s === 'open' ? 'success' : s === 'closed' ? 'info' : 'warning';
</script>

<template>
  <div class="space-y-3">
    <section class="ns-card p-4">
      <div class="mb-3 flex items-center gap-2">
        <el-icon class="text-[var(--ns-primary)]"><ScanLine /></el-icon>
        <h1 class="text-sm font-semibold">TCP 端口扫描</h1>
        <span class="text-xs ns-muted">基于真实 TCP 连接响应判断；超时标记为 Unknown，不误判为 Closed</span>
      </div>
      <div class="grid gap-3 lg:grid-cols-4">
        <div>
          <div class="ns-panel-title mb-1">目标 IP</div>
          <el-input v-model="ip" class="mono" placeholder="192.168.1.1" />
        </div>
        <div class="lg:col-span-2">
          <div class="ns-panel-title mb-1">端口列表（支持 80,443 或 8000-8010）</div>
          <el-input v-model="portText" class="mono" placeholder="22,80,443" />
        </div>
        <div>
          <div class="ns-panel-title mb-1">超时 (ms)</div>
          <el-input-number v-model="timeoutMs" :min="50" :max="10000" :step="100" class="w-full" />
        </div>
      </div>
      <div class="mt-3 flex flex-wrap items-center gap-2">
        <el-button type="primary" :icon="ScanLine" :loading="scan.portScanning" @click="run">开始扫描</el-button>
        <el-checkbox v-model="serviceDetection">尝试服务识别（协议握手/Banner）</el-checkbox>
        <div class="flex-1" />
        <el-tag v-for="p in presets" :key="p.name" size="small" class="cursor-pointer" @click="portText = p.ports.join(',')">
          {{ p.name }}
        </el-tag>
      </div>
    </section>

    <section class="ns-card">
      <div class="flex items-center justify-between border-b border-[var(--ns-border)] px-3 py-2">
        <div class="flex items-center gap-2">
          <span class="text-xs font-medium">端口扫描结果</span>
          <el-radio-group v-model="filter" size="small">
            <el-radio-button value="all">全部</el-radio-button>
            <el-radio-button value="open">Open</el-radio-button>
            <el-radio-button value="closed">Closed</el-radio-button>
            <el-radio-button value="unknown">Unknown</el-radio-button>
          </el-radio-group>
        </div>
        <span class="text-xs ns-muted">{{ rows.length }} 条结果</span>
      </div>
      <el-table :data="rows" size="small" border max-height="520" empty-text="尚无端口扫描结果">
        <el-table-column prop="port" label="端口" width="90" sortable />
        <el-table-column prop="protocol" label="协议" width="80" />
        <el-table-column prop="state" label="状态" width="100">
          <template #default="{ row }"><el-tag size="small" :type="stateType(row.state)">{{ row.state }}</el-tag></template>
        </el-table-column>
        <el-table-column label="服务">
          <template #default="{ row }">
            <span>{{ row.service?.name ?? 'Unknown' }}</span>
            <span v-if="row.service?.version" class="ns-muted"> {{ row.service.version }}</span>
          </template>
        </el-table-column>
        <el-table-column label="识别依据">
          <template #default="{ row }">{{ row.service?.method ?? '—' }}</template>
        </el-table-column>
        <el-table-column label="置信度" width="100">
          <template #default="{ row }">{{ row.service ? `${Math.round(row.service.confidence * 100)}%` : '—' }}</template>
        </el-table-column>
        <el-table-column label="响应(ms)" width="100">
          <template #default="{ row }">{{ row.response_time_ms?.toFixed(1) ?? '—' }}</template>
        </el-table-column>
        <el-table-column label="Banner">
          <template #default="{ row }">
            <span class="mono truncate block max-w-64" :title="row.service?.banner ?? ''">{{ row.service?.banner ?? '—' }}</span>
          </template>
        </el-table-column>
      </el-table>
    </section>
  </div>
</template>
