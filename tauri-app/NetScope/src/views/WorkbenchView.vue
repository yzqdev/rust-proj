<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { ElMessage, ElMessageBox } from 'element-plus';
import { Radar, Play, Pause, Square, Download, Bookmark } from 'lucide-vue-next';
import StatCard from '@/components/StatCard.vue';
import ScanConfigPanel from '@/components/ScanConfigPanel.vue';
import DeviceTable from '@/components/DeviceTable.vue';
import DeviceDetailDrawer from '@/components/DeviceDetailDrawer.vue';
import ExportDialog from '@/components/ExportDialog.vue';
import { api } from '@/services/tauri';
import { useAppStore } from '@/stores/app';
import { useScanStore } from '@/stores/scan';
import type { Device, ScanConfig, ScanTemplate } from '@/types';

const app = useAppStore();
const scan = useScanStore();
const config = ref<ScanConfig>({
  name: '', target: app.activeInterface?.cidr ?? '', method: 'icmp',
  timeout_ms: 800, concurrency: 64, resolve_hostname: true, resolve_mac: true,
  scan_ports: false, ports: [], service_detection: false, rate_limit_ms: 0,
  max_targets: 65536, risk_acknowledged: false,
});
const exportVisible = ref(false);
const templates = ref<ScanTemplate[]>([]);
const selectedTemplate = ref('');

const statCards = computed(() => {
  const s = scan.statistics;
  const elapsed = s.elapsed_ms / 1000;
  return [
    { label: '扫描 IP 数量', value: s.total, hint: `已完成 ${s.completed}` },
    { label: '在线设备', value: s.up, tone: 'success' as const, hint: `${s.total ? ((s.up / Math.max(1, s.completed)) * 100).toFixed(0) : 0}% 响应率` },
    { label: '离线设备', value: s.down, hint: '未响应探测' },
    { label: '开放端口', value: s.open_ports, tone: 'warning' as const, hint: '已确认连接成功' },
    { label: '扫描速度', value: s.hosts_per_second.toFixed(1), hint: '台 / 秒' },
    { label: '扫描耗时', value: `${elapsed.toFixed(1)}s`, hint: scan.state === 'running' ? '进行中' : '本次任务' },
  ];
});

async function loadTemplates() {
  try { templates.value = await api.listTemplates(); } catch { /* 忽略 */ }
}
onMounted(() => {
  loadTemplates();
  const rerun = sessionStorage.getItem('netscope:rerun-config');
  if (rerun) {
    try { config.value = JSON.parse(rerun) as ScanConfig; } catch { /* ignore */ }
    sessionStorage.removeItem('netscope:rerun-config');
  }
});

function applySettings() {
  config.value = {
    ...config.value,
    timeout_ms: app.settings.default_timeout_ms,
    concurrency: app.settings.default_concurrency,
    ports: [...app.settings.default_ports],
    method: app.settings.default_method,
    resolve_hostname: app.settings.resolve_hostname,
    resolve_mac: app.settings.resolve_mac,
    service_detection: app.settings.service_detection,
    scan_ports: app.settings.scan_ports,
  };
}

function onTemplateChange(id: string) {
  const t = templates.value.find((x) => x.id === id);
  if (t) config.value = { ...t.config };
}

async function start() {
  if (!config.value.target.trim()) { ElMessage.warning('请输入扫描目标'); return; }
  try {
    const preview = await api.analyzeTarget(config.value.target, config.value.max_targets);
    if (preview.count === 0) { ElMessage.error(preview.warnings[0] ?? '无效目标'); return; }
    if (preview.risk === 'high' && app.settings.public_range_warning && !config.value.risk_acknowledged) {
      await ElMessageBox.confirm(
        `${preview.warnings.join('；')}\n\n请确认你有权扫描这些地址。继续？`,
        '扫描风险确认',
        { type: 'warning', confirmButtonText: '我已获授权，继续', cancelButtonText: '取消' },
      );
      config.value.risk_acknowledged = true;
    }
    if (preview.count > app.settings.large_scan_threshold) {
      await ElMessageBox.confirm(
        `本次扫描 ${preview.count} 个地址，超过阈值 ${app.settings.large_scan_threshold}。继续？`,
        '大范围扫描提醒', { type: 'warning' },
      );
    }
    await scan.start(config.value);
  } catch (e) {
    if (e !== 'cancel' && e !== 'close') app.toast('error', app.messageOf(e));
  }
}

async function saveAsTemplate() {
  if (!config.value.target) { ElMessage.warning('请先填写目标'); return; }
  try {
    const { value: name } = await ElMessageBox.prompt('输入模板名称', '保存扫描模板', {
      inputPattern: /\S+/, inputErrorMessage: '名称不能为空',
    });
    if (!name) return;
    await api.saveTemplate({
      id: crypto.randomUUID(), name, description: config.value.target,
      config: config.value, created_at: new Date().toISOString(),
    });
    await loadTemplates();
    app.toast('success', '模板已保存');
  } catch (e) { app.toast('error', app.messageOf(e)); }
}

function stateLabel(s: string) {
  return ({ running: '扫描中', paused: '已暂停', completed: '已完成', cancelled: '已取消', failed: '失败' } as Record<string, string>)[s] ?? s;
}
function showDetail(device: Device) { scan.detailIp = device.ip; }
function scanPortsOf(device: Device) {
  void scan.runPortScan(device.ip, config.value.ports.length ? config.value.ports : app.settings.default_ports,
    config.value.timeout_ms, config.value.service_detection);
}
</script>

<template>
  <div class="space-y-3">
    <!-- 顶部：目标与控制 -->
    <section class="ns-card p-3.5">
      <div class="mb-3 flex items-center justify-between">
        <div class="flex items-center gap-2">
          <el-icon class="text-[var(--ns-primary)]"><Radar /></el-icon>
          <h1 class="text-sm font-semibold">新建扫描</h1>
          <el-select v-model="selectedTemplate" placeholder="载入模板" size="small" class="w-36" clearable @change="onTemplateChange">
            <el-option v-for="t in templates" :key="t.id" :label="t.name" :value="t.id" />
          </el-select>
        </div>
        <div class="flex items-center gap-2">
          <el-button size="small" @click="applySettings">恢复默认配置</el-button>
          <el-button size="small" @click="saveAsTemplate"><el-icon><Bookmark /></el-icon> 存为模板</el-button>
        </div>
      </div>
      <ScanConfigPanel v-model="config" :disabled="scan.state === 'running' || scan.state === 'paused'" />
      <div class="mt-3 flex items-center gap-2 border-t border-[var(--ns-border)] pt-3">
        <el-button type="primary" :icon="Radar" :disabled="scan.state === 'running' || scan.state === 'paused'" @click="start">开始扫描</el-button>
        <el-button v-if="scan.state === 'running'" :icon="Pause" @click="scan.pause()">暂停</el-button>
        <el-button v-if="scan.state === 'paused'" type="primary" :icon="Play" @click="scan.resume()">继续</el-button>
        <el-button v-if="scan.state === 'running' || scan.state === 'paused'" type="danger" plain :icon="Square" @click="scan.cancel()">取消</el-button>
        <el-progress v-if="scan.state === 'running' || scan.state === 'paused'"
          :percentage="Math.round(scan.progress)" class="ml-2 flex-1" :stroke-width="6" />
      </div>
    </section>

    <!-- 统计卡片 -->
    <section class="grid grid-cols-2 gap-2.5 md:grid-cols-3 xl:grid-cols-6">
      <StatCard v-for="card in statCards" :key="card.label" v-bind="card" />
    </section>

    <!-- 结果表格 -->
    <section class="ns-card">
      <div class="flex items-center justify-between border-b border-[var(--ns-border)] px-3 py-2">
        <div class="flex items-center gap-2">
          <span class="text-xs font-medium">扫描结果</span>
          <el-tag v-if="scan.state" size="small" :type="scan.state === 'completed' ? 'success' : scan.state === 'running' ? 'primary' : 'info'">
            {{ stateLabel(scan.state) }}
          </el-tag>
        </div>
        <div class="flex gap-1.5">
          <el-button size="small" :icon="Download" :disabled="!scan.devices.length" @click="exportVisible = true">导出</el-button>
          <el-button size="small" :disabled="!scan.taskId" @click="scan.refresh().catch((e) => app.toast('error', app.messageOf(e)))">刷新</el-button>
        </div>
      </div>
      <div class="h-[360px]">
        <DeviceTable :devices="scan.devices" :height="360"
          @detail="showDetail" @favorite="(d) => api.setFavorite(d.ip, d.mac, d.hostname, !d.favorite)"
          @note="showDetail" @scan-ports="scanPortsOf" />
      </div>
    </section>

    <DeviceDetailDrawer :device="scan.selectedDevice" @close="scan.detailIp = null" />
    <ExportDialog v-model:visible="exportVisible" :devices="scan.devices" />
  </div>
</template>
