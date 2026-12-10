<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { open } from '@tauri-apps/plugin-dialog';
import { api } from '@/services/tauri';
import { useAppStore } from '@/stores/app';
import type { AppSettings, ScanConfig, TargetPreview } from '@/types';
import { Search, Upload, TriangleAlert } from 'lucide-vue-next';

const props = defineProps<{ modelValue: ScanConfig; disabled?: boolean }>();
const emit = defineEmits<{ (e: 'update:modelValue', value: ScanConfig): void }>();
const app = useAppStore();
const preview = ref<TargetPreview | null>(null);
const previewLoading = ref(false);
const portInput = ref('');

const config = computed({
  get: () => props.modelValue,
  set: (v) => emit('update:modelValue', v),
});

function patch(p: Partial<ScanConfig>) {
  emit('update:modelValue', { ...props.modelValue, ...p });
}

watch(() => props.modelValue.target, async () => {
  previewLoading.value = true;
  try {
    preview.value = await api.analyzeTarget(props.modelValue.target, props.modelValue.max_targets);
  } catch {
    preview.value = null;
  } finally {
    previewLoading.value = false;
  }
}, { immediate: true });

function useInterfaceCidr() {
  const cidr = app.activeInterface?.cidr;
  if (cidr) patch({ target: cidr });
}

async function importFile() {
  const path = await open({ title: '选择包含 IP 地址的文本文件', filters: [{ name: '文本', extensions: ['txt', 'csv'] }] });
  if (!path) return;
  try {
    const content = await api.readTargetFile(path);
    patch({ target: content.replace(/[\r\n]+/g, ',').trim() });
  } catch (e) {
    app.toast('error', `读取文件失败: ${app.messageOf(e)}`);
  }
}

function applyPreset(ports: number[]) {
  patch({ ports });
  portInput.value = ports.join(',');
}

async function commitPorts() {
  if (!portInput.value.trim()) { patch({ ports: [] }); return; }
  try {
    patch({ ports: await api.parsePorts(portInput.value) });
  } catch (e) {
    app.toast('error', app.messageOf(e));
  }
}

watch(() => props.modelValue.ports, (ports) => {
  if (ports.join(',') !== portInput.value) portInput.value = ports.join(',');
}, { immediate: true });

defineExpose({ applySettings: (s: AppSettings) => patch({
  timeout_ms: s.default_timeout_ms, concurrency: s.default_concurrency,
  ports: s.default_ports, method: s.default_method,
  resolve_hostname: s.resolve_hostname, resolve_mac: s.resolve_mac,
  service_detection: s.service_detection, scan_ports: s.scan_ports,
}) });
</script>

<template>
  <div class="space-y-4">
    <!-- 目标输入 -->
    <section>
      <div class="mb-2 flex items-center justify-between">
        <div class="ns-panel-title">扫描目标</div>
        <div class="flex gap-1">
          <el-button size="small" link @click="useInterfaceCidr">当前网段</el-button>
          <el-button size="small" link :icon="Upload" :disabled="disabled" @click="importFile">导入文件</el-button>
        </div>
      </div>
      <el-input v-model="config.target" :disabled="disabled" type="textarea" :rows="3" resize="none"
        placeholder="192.168.1.1  或  192.168.1.0/24  或  192.168.1.1-192.168.1.100" class="mono" />
      <div class="mt-1.5 flex min-h-5 items-center gap-2 text-[11px]">
        <template v-if="previewLoading"><el-icon class="is-loading"><Search /></el-icon> 解析中…</template>
        <template v-else-if="preview">
          <el-tag size="small" :type="preview.risk === 'high' ? 'danger' : preview.risk === 'medium' ? 'warning' : 'success'">
            {{ preview.count }} 个目标
          </el-tag>
          <span v-if="preview.first" class="mono ns-muted">{{ preview.first }} → {{ preview.last }}</span>
          <span v-for="w in preview.warnings" :key="w" class="flex items-center gap-1 text-[var(--ns-warning)]">
            <el-icon><TriangleAlert /></el-icon>{{ w }}
          </span>
        </template>
      </div>
      <el-checkbox v-if="preview?.risk === 'high' && preview.warnings.length && preview.count > 0"
        v-model="config.risk_acknowledged" class="mt-1 text-[var(--ns-danger)]">
        我已确认有权扫描上述目标
      </el-checkbox>
    </section>

    <!-- 模式 -->
    <section>
      <div class="ns-panel-title mb-2">探测方式</div>
      <el-radio-group v-model="config.method" :disabled="disabled" size="small">
        <el-radio-button value="icmp">ICMP Ping</el-radio-button>
        <el-radio-button value="tcp">TCP Connect</el-radio-button>
        <el-radio-button value="arp">ARP 邻居</el-radio-button>
        <el-radio-button value="udp">UDP 探测</el-radio-button>
        <el-radio-button value="combined">组合探测</el-radio-button>
      </el-radio-group>
    </section>

    <!-- 性能参数 -->
    <section class="grid grid-cols-3 gap-3">
      <div>
        <div class="ns-panel-title mb-1.5">超时 (ms)</div>
        <el-input-number v-model="config.timeout_ms" :min="10" :max="10000" :step="100" :disabled="disabled" size="small" class="w-full" />
      </div>
      <div>
        <div class="ns-panel-title mb-1.5">并发数</div>
        <el-input-number v-model="config.concurrency" :min="1" :max="512" :disabled="disabled" size="small" class="w-full" />
      </div>
      <div>
        <div class="ns-panel-title mb-1.5">速率(ms/台)</div>
        <el-input-number v-model="config.rate_limit_ms" :min="0" :max="10000" :step="10" :disabled="disabled" size="small" class="w-full" />
      </div>
    </section>

    <!-- 探测选项 -->
    <section>
      <div class="ns-panel-title mb-1.5">探测选项</div>
      <div class="flex flex-wrap gap-x-5 gap-y-1">
        <el-checkbox v-model="config.resolve_hostname" :disabled="disabled">解析主机名</el-checkbox>
        <el-checkbox v-model="config.resolve_mac" :disabled="disabled">获取 MAC / 厂商</el-checkbox>
        <el-checkbox v-model="config.scan_ports" :disabled="disabled">扫描端口</el-checkbox>
        <el-checkbox v-model="config.service_detection" :disabled="disabled || !config.scan_ports">服务识别</el-checkbox>
      </div>
    </section>

    <!-- 端口 -->
    <section v-if="config.scan_ports">
      <div class="ns-panel-title mb-1.5">扫描端口</div>
      <el-input v-model="portInput" :disabled="disabled" placeholder="80,443,8000-8010" class="mono" @blur="commitPorts" @keyup.enter="commitPorts" />
      <div class="mt-1.5 flex flex-wrap gap-1">
        <el-button v-for="p in [
          { name: '常用', v: [21,22,53,80,443,445,3389,3306,8080] },
          { name: 'Web', v: [80,443,8080,8443] },
          { name: '数据库', v: [3306,5432,6379,27017] },
        ]" :key="p.name" size="small" @click="applyPreset([...p.v])">{{ p.name }}</el-button>
      </div>
    </section>
  </div>
</template>
