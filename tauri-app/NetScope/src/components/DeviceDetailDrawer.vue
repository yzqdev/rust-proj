<script setup lang="ts">
import { ref, watch } from 'vue';
import { ElMessage } from 'element-plus';
import { Star, Copy, FolderOpen } from 'lucide-vue-next';
import { api } from '@/services/tauri';
import { useAppStore } from '@/stores/app';
import { useScanStore } from '@/stores/scan';
import type { Device } from '@/types';

const props = defineProps<{ device: Device | null }>();
const emit = defineEmits<{ (e: 'close'): void }>();
const app = useAppStore();
const scan = useScanStore();
const note = ref('');
const noteLoading = ref(false);

watch(() => props.device, async (d) => {
  note.value = d?.note ?? '';
  if (d) {
    try { note.value = (await api.getNote(d.ip)) ?? d.note ?? ''; } catch { /* 使用缓存备注 */ }
  }
}, { immediate: true });

async function saveNote() {
  if (!props.device) return;
  noteLoading.value = true;
  try {
    await api.setNote(props.device.ip, note.value);
    props.device.note = note.value;
    ElMessage.success('备注已保存');
  } catch (e) { ElMessage.error(app.messageOf(e)); }
  finally { noteLoading.value = false; }
}

async function toggleFavorite() {
  if (!props.device) return;
  const next = !props.device.favorite;
  await api.setFavorite(props.device.ip, props.device.mac, props.device.hostname, next);
  props.device.favorite = next;
  ElMessage.success(next ? '已收藏' : '已取消收藏');
}

async function copyText(text: string | null) {
  if (!text) return;
  await navigator.clipboard.writeText(text);
  ElMessage.success('已复制');
}

function scanPorts() {
  if (!props.device) return;
  emit('close');
  void scan.runPortScan(props.device.ip, app.settings.default_ports, app.settings.default_timeout_ms, app.settings.service_detection);
}
</script>

<template>
  <el-drawer :model-value="!!device" direction="rtl" size="460px" :with-header="false" @close="emit('close')">
    <div v-if="device" class="flex h-full flex-col">
      <div class="flex items-start justify-between border-b border-[var(--ns-border)] px-5 py-4">
        <div>
          <div class="mono text-lg font-semibold">{{ device.ip }}</div>
          <div class="mt-0.5 text-xs ns-muted">
            {{ device.hostname || '未解析主机名' }} · {{ device.mac_vendor || '厂商未知' }}
          </div>
        </div>
        <button class="rounded p-1 text-lg leading-none hover:bg-[var(--ns-surface-muted)]" @click="emit('close')">×</button>
      </div>

      <div class="min-h-0 flex-1 overflow-auto px-5 py-4">
        <div class="ns-panel-title mb-2">基础信息</div>
        <el-descriptions :column="1" border size="small">
          <el-descriptions-item label="IP 地址"><span class="mono">{{ device.ip }}</span></el-descriptions-item>
          <el-descriptions-item label="MAC 地址">
            <span class="mono">{{ device.mac ?? '未获取' }}</span>
            <el-button v-if="device.mac" link size="small" @click="copyText(device.mac)"><el-icon><Copy /></el-icon></el-button>
          </el-descriptions-item>
          <el-descriptions-item label="主机名称">{{ device.hostname ?? '未解析 / 不支持' }}</el-descriptions-item>
          <el-descriptions-item label="在线状态">
            <span class="inline-flex items-center gap-1"><i class="ns-status-dot" :class="`ns-dot-${device.status}`" />{{ device.status }}</span>
          </el-descriptions-item>
          <el-descriptions-item label="响应时间">{{ device.response_time_ms?.toFixed(2) ?? '—' }} ms</el-descriptions-item>
          <el-descriptions-item label="TTL">{{ device.ttl ?? '—' }}</el-descriptions-item>
          <el-descriptions-item label="系统线索">{{ device.os_guess ?? '无足够线索' }}</el-descriptions-item>
          <el-descriptions-item label="探测方式">{{ device.detection_methods.join(', ') || '—' }}</el-descriptions-item>
          <el-descriptions-item label="最后发现">{{ new Date(device.last_seen).toLocaleString() }}</el-descriptions-item>
        </el-descriptions>

        <div class="ns-panel-title mb-2 mt-5">端口与服务</div>
        <el-table :data="device.ports" size="small" border max-height="240" empty-text="未扫描端口">
          <el-table-column prop="port" label="端口" width="70" />
          <el-table-column prop="state" label="状态" width="85" />
          <el-table-column label="服务">
            <template #default="{ row }">{{ row.service?.name ?? 'Unknown' }}</template>
          </el-table-column>
          <el-table-column label="版本/置信度">
            <template #default="{ row }">
              {{ row.service?.version ?? '—' }}
              <span v-if="row.service" class="ns-muted">({{ (row.service.confidence * 100).toFixed(0) }}%)</span>
            </template>
          </el-table-column>
        </el-table>

        <div class="ns-panel-title mb-2 mt-5">备注</div>
        <el-input v-model="note" type="textarea" :rows="3" maxlength="2000" show-word-limit placeholder="记录设备位置、用途等信息" />
        <el-button class="mt-2" size="small" type="primary" :loading="noteLoading" @click="saveNote">保存备注</el-button>
      </div>

      <div class="flex flex-wrap gap-2 border-t border-[var(--ns-border)] px-5 py-3">
        <el-button size="small" @click="scanPorts"><el-icon><FolderOpen /></el-icon> 扫描端口</el-button>
        <el-button size="small" :type="device.favorite ? 'warning' : 'default'" @click="toggleFavorite">
          <el-icon><Star /></el-icon> {{ device.favorite ? '取消收藏' : '收藏' }}
        </el-button>
        <el-button size="small" @click="copyText(device.ip)"><el-icon><Copy /></el-icon> 复制 IP</el-button>
      </div>
    </div>
  </el-drawer>
</template>
