<script setup lang="ts">
import { ref } from 'vue';
import { ElMessage } from 'element-plus';
import { Copy, Info, Pencil, ScanLine } from 'lucide-vue-next';
import type { Device, PortState } from '@/types';

const props = defineProps<{ devices: Device[]; height?: number; emptyText?: string }>();
const emit = defineEmits<{
  (e: 'detail', device: Device): void;
  (e: 'favorite', device: Device): void;
  (e: 'note', device: Device): void;
  (e: 'scan-ports', device: Device): void;
}>();

const context = ref<{ x: number; y: number; device: Device } | null>(null);
const visibleFields = ref<string[]>(['ip', 'hostname', 'mac', 'vendor', 'status', 'ports', 'rtt', 'ttl', 'os']);
void props;

const fieldOptions = [
  { key: 'ip', label: 'IP 地址' },
  { key: 'hostname', label: '主机名' },
  { key: 'mac', label: 'MAC 地址' },
  { key: 'vendor', label: '厂商' },
  { key: 'status', label: '状态' },
  { key: 'ports', label: '开放端口' },
  { key: 'rtt', label: 'RTT(ms)' },
  { key: 'ttl', label: 'TTL' },
  { key: 'os', label: '系统线索' },
];

const openPorts = (d: Device) => d.ports.filter((p) => p.state === 'open' as PortState);

async function copy(text: string | null | undefined) {
  if (!text) return;
  try { await navigator.clipboard.writeText(text); ElMessage.success('已复制'); }
  catch { ElMessage.warning('剪贴板不可用'); }
}

function onRowContext(row: Device, e: Event) {
  const mouse = e as MouseEvent;
  mouse.preventDefault();
  context.value = { x: mouse.clientX, y: mouse.clientY, device: row };
}

function action(key: string) {
  const d = context.value?.device;
  context.value = null;
  if (!d) return;
  if (key === 'detail') emit('detail', d);
  else if (key === 'copy-ip') void copy(d.ip);
  else if (key === 'copy-mac') void copy(d.mac);
  else if (key === 'note') emit('note', d);
  else if (key === 'ports') emit('scan-ports', d);
}
</script>

<template>
  <div class="flex h-full flex-col">
    <div class="flex items-center justify-between border-b border-[var(--ns-border)] px-3 py-2">
      <span class="text-xs ns-muted">共 {{ devices.length }} 台设备 · 右键查看更多操作 · 双击查看详情</span>
      <el-popover placement="bottom-end" :width="180" trigger="click">
        <template #reference>
          <button class="inline-flex items-center gap-1 rounded px-2 py-1 text-xs hover:bg-[var(--ns-surface-muted)]">列</button>
        </template>
        <div class="space-y-1">
          <el-checkbox v-for="f in fieldOptions" :key="f.key" v-model="visibleFields" :value="f.key" :label="f.label" />
        </div>
      </el-popover>
    </div>

    <el-table :data="devices" size="small" border stripe
      :max-height="height ?? 360" :height="height ?? 360"
      @row-contextmenu="onRowContext"
      @row-dblclick="(row: Device) => emit('detail', row)">
      <el-table-column v-if="visibleFields.includes('ip')" prop="ip" label="IP 地址" min-width="140">
        <template #default="{ row }"><span class="mono font-medium">{{ row.ip }}</span></template>
      </el-table-column>
      <el-table-column v-if="visibleFields.includes('hostname')" prop="hostname" label="主机名" min-width="150" show-overflow-tooltip>
        <template #default="{ row }">{{ row.hostname ?? '—' }}</template>
      </el-table-column>
      <el-table-column v-if="visibleFields.includes('mac')" prop="mac" label="MAC 地址" min-width="150" show-overflow-tooltip>
        <template #default="{ row }"><span class="mono">{{ row.mac ?? '—' }}</span></template>
      </el-table-column>
      <el-table-column v-if="visibleFields.includes('vendor')" prop="mac_vendor" label="厂商" min-width="170" show-overflow-tooltip>
        <template #default="{ row }">{{ row.mac_vendor ?? '—' }}</template>
      </el-table-column>
      <el-table-column v-if="visibleFields.includes('status')" prop="status" label="状态" min-width="85">
        <template #default="{ row }">
          <span class="inline-flex items-center gap-1">
            <i class="ns-status-dot" :class="`ns-dot-${row.status}`" />
            {{ row.status === 'up' ? '在线' : row.status === 'down' ? '离线' : '未知' }}
          </span>
        </template>
      </el-table-column>
      <el-table-column v-if="visibleFields.includes('ports')" label="开放端口" min-width="200" show-overflow-tooltip>
        <template #default="{ row }">
          <span class="mono">{{ openPorts(row).length ? openPorts(row).map((p) => p.port).join(', ') : '—' }}</span>
        </template>
      </el-table-column>
      <el-table-column v-if="visibleFields.includes('rtt')" label="RTT(ms)" min-width="100">
        <template #default="{ row }"><span class="mono">{{ row.response_time_ms?.toFixed(1) ?? '—' }}</span></template>
      </el-table-column>
      <el-table-column v-if="visibleFields.includes('ttl')" prop="ttl" label="TTL" min-width="70">
        <template #default="{ row }"><span class="mono">{{ row.ttl ?? '—' }}</span></template>
      </el-table-column>
      <el-table-column v-if="visibleFields.includes('os')" prop="os_guess" label="系统线索" min-width="170" show-overflow-tooltip>
        <template #default="{ row }">{{ row.os_guess ?? '—' }}</template>
      </el-table-column>
      <template #empty>
        <div class="flex h-40 flex-col items-center justify-center gap-2 ns-muted">
          <el-icon :size="28"><Info /></el-icon>
          <span>{{ emptyText ?? '暂无设备数据，启动扫描后结果会显示在这里' }}</span>
        </div>
      </template>
    </el-table>

    <Teleport to="body">
      <div v-if="context" class="fixed z-[3500] w-40 rounded-md border border-[var(--ns-border)] bg-[var(--ns-surface)] p-1 shadow-xl"
        :style="{ left: `${context.x}px`, top: `${context.y}px` }" @click="context = null">
        <button v-for="item in [
          { key: 'detail', label: '查看详情', icon: Info },
          { key: 'copy-ip', label: '复制 IP', icon: Copy },
          { key: 'copy-mac', label: '复制 MAC', icon: Copy },
          { key: 'ports', label: '扫描端口', icon: ScanLine },
          { key: 'note', label: '添加备注', icon: Pencil },
        ]" :key="item.key"
          class="flex w-full items-center gap-2 rounded px-2 py-1.5 text-left text-xs hover:bg-[var(--ns-surface-muted)]"
          @click="action(item.key)">
          <el-icon><component :is="item.icon" /></el-icon>{{ item.label }}
        </button>
      </div>
    </Teleport>
  </div>
</template>
