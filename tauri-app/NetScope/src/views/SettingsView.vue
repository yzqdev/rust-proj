<script setup lang="ts">
import { ref, watch } from 'vue';
import { open } from '@tauri-apps/plugin-dialog';
import { Settings, Upload } from 'lucide-vue-next';
import { api } from '@/services/tauri';
import { useAppStore } from '@/stores/app';
import type { AppSettings } from '@/types';

const app = useAppStore();
const form = ref<AppSettings>({ ...app.settings });
const saving = ref(false);
const ouiBusy = ref(false);
const portText = ref(form.value.default_ports.join(','));

watch(() => app.settings, (s) => {
  form.value = { ...s };
  portText.value = s.default_ports.join(',');
}, { deep: true });

function commitPorts() {
  form.value.default_ports = portText.value.split(/[,;\s]+/).map((p) => Number(p.trim()))
    .filter((p) => Number.isInteger(p) && p > 0 && p <= 65535);
}

async function save() {
  commitPorts();
  saving.value = true;
  await app.updateSettings(form.value);
  saving.value = false;
}

async function importOui() {
  const path = await open({ title: '选择 OUI 数据库（IEEE CSV / 文本）', filters: [{ name: 'OUI', extensions: ['csv', 'txt'] }] });
  if (!path) return;
  ouiBusy.value = true;
  try {
    const count = await api.importOui(path);
    app.toast('success', `已导入 ${count} 条 OUI 记录，重启应用后生效`);
  } catch (e) { app.toast('error', app.messageOf(e)); }
  finally { ouiBusy.value = false; }
}
</script>

<template>
  <div class="mx-auto max-w-3xl space-y-3">
    <section class="ns-card flex items-center gap-2 p-4">
      <el-icon class="text-[var(--ns-primary)]"><Settings /></el-icon>
      <div>
        <h1 class="text-sm font-semibold">应用设置</h1>
        <p class="text-xs ns-muted">配置保存在本地 SQLite，不会上传到外部服务。</p>
      </div>
    </section>

    <section class="ns-card p-5">
      <div class="ns-panel-title mb-4">外观与语言</div>
      <el-form label-width="140px" size="small">
        <el-form-item label="主题">
          <el-radio-group v-model="form.theme">
            <el-radio-button value="light">浅色</el-radio-button>
            <el-radio-button value="dark">深色</el-radio-button>
            <el-radio-button value="system">跟随系统</el-radio-button>
          </el-radio-group>
        </el-form-item>
        <el-form-item label="语言">
          <el-select v-model="form.language" class="w-40">
            <el-option label="简体中文" value="zh-CN" />
          </el-select>
        </el-form-item>
      </el-form>
    </section>

    <section class="ns-card p-5">
      <div class="ns-panel-title mb-4">默认扫描参数</div>
      <el-form label-width="140px" size="small">
        <el-form-item label="探测方式">
          <el-select v-model="form.default_method" class="w-52">
            <el-option label="ICMP Echo" value="icmp" />
            <el-option label="TCP Connect" value="tcp" />
            <el-option label="ARP 邻居表" value="arp" />
            <el-option label="UDP 探测（启发式）" value="udp" />
            <el-option label="组合探测" value="combined" />
          </el-select>
        </el-form-item>
        <el-form-item label="超时 (ms)"><el-input-number v-model="form.default_timeout_ms" :min="10" :max="10000" /></el-form-item>
        <el-form-item label="并发数"><el-input-number v-model="form.default_concurrency" :min="1" :max="512" /></el-form-item>
        <el-form-item label="默认端口">
          <el-input v-model="portText" placeholder="80,443,22" class="mono w-80" @blur="commitPorts" />
        </el-form-item>
        <el-form-item label="默认启用项">
          <div class="flex flex-wrap gap-4">
            <el-checkbox v-model="form.resolve_hostname">解析主机名</el-checkbox>
            <el-checkbox v-model="form.resolve_mac">获取 MAC</el-checkbox>
            <el-checkbox v-model="form.scan_ports">端口扫描</el-checkbox>
            <el-checkbox v-model="form.service_detection">服务识别</el-checkbox>
          </div>
        </el-form-item>
      </el-form>
    </section>

    <section class="ns-card p-5">
      <div class="ns-panel-title mb-4">安全与数据</div>
      <el-form label-width="140px" size="small">
        <el-form-item label="大范围提醒阈值">
          <el-input-number v-model="form.large_scan_threshold" :min="16" :max="100000" />
        </el-form-item>
        <el-form-item label="公网地址警告"><el-switch v-model="form.public_range_warning" /></el-form-item>
        <el-form-item label="自动保存历史"><el-switch v-model="form.auto_save_history" /></el-form-item>
        <el-form-item label="OUI 数据库">
          <el-button :icon="Upload" :loading="ouiBusy" @click="importOui">导入 IEEE OUI 文件</el-button>
          <span class="ml-2 text-xs ns-muted">内置常用前缀，可扩展完整数据库</span>
        </el-form-item>
        <el-form-item label="数据目录">
          <span class="mono text-xs break-all">{{ app.dataDir || '—' }}</span>
        </el-form-item>
      </el-form>
    </section>

    <div class="flex justify-end pb-6">
      <el-button type="primary" :loading="saving" @click="save">保存所有设置</el-button>
    </div>
  </div>
</template>
