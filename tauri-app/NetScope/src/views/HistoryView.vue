<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { ElMessageBox } from 'element-plus';
import { RefreshCw, Trash2, Files } from 'lucide-vue-next';
import { api } from '@/services/tauri';
import { useAppStore } from '@/stores/app';
import { useRouter } from 'vue-router';
import type { ScanConfig, ScanDiff, ScanHistoryRecord } from '@/types';

const app = useAppStore();
const router = useRouter();
const records = ref<ScanHistoryRecord[]>([]);
const loading = ref(false);
const selected = ref<string[]>([]);
const diff = ref<ScanDiff | null>(null);

async function load() {
  loading.value = true;
  try { records.value = await api.listHistory(500); }
  catch (e) { app.toast('error', app.messageOf(e)); }
  finally { loading.value = false; }
}
onMounted(load);

async function remove(id: string) {
  await ElMessageBox.confirm('删除该扫描历史？此操作不可撤销。', '确认删除', { type: 'warning' });
  await api.deleteHistory(id);
  app.toast('success', '已删除');
  await load();
}

async function rerun(record: ScanHistoryRecord) {
  try {
    const cfg = JSON.parse(record.config_json || '{}') as ScanConfig;
    cfg.target = record.target;
    cfg.risk_acknowledged = true;
    sessionStorage.setItem('netscope:rerun-config', JSON.stringify(cfg));
    await router.push('/workbench');
    app.toast('info', '配置已载入工作台，请确认后重新启动');
  } catch (e) { app.toast('error', app.messageOf(e)); }
}

async function compare() {
  if (selected.value.length !== 2) { app.toast('warning', '请选择两条历史记录进行对比'); return; }
  try { diff.value = await api.compareHistory(selected.value[0], selected.value[1]); }
  catch (e) { app.toast('error', app.messageOf(e)); }
}

const fmtDate = (s: string) => new Date(s).toLocaleString('zh-CN');
const duration = (ms: number) => `${(ms / 1000).toFixed(1)}s`;
</script>

<template>
  <div class="space-y-3">
    <section class="ns-card flex items-center justify-between p-4">
      <div class="flex items-center gap-2">
        <el-icon class="text-[var(--ns-primary)]"><Files /></el-icon>
        <div>
          <h1 class="text-sm font-semibold">扫描历史</h1>
          <p class="text-xs ns-muted">保存的扫描任务与结果快照，支持重新执行和对比。</p>
        </div>
      </div>
      <div class="flex gap-2">
        <el-button size="small" :icon="RefreshCw" :loading="loading" @click="load">刷新</el-button>
        <el-button size="small" :disabled="selected.length !== 2" @click="compare">对比选中两项</el-button>
      </div>
    </section>

    <section class="ns-card">
      <el-table :data="records" size="small" border max-height="460" @selection-change="(rows: ScanHistoryRecord[]) => selected = rows.map((r) => r.id)">
        <el-table-column type="selection" width="42" />
        <el-table-column prop="name" label="名称" min-width="150" show-overflow-tooltip />
        <el-table-column prop="target" label="目标" min-width="180" show-overflow-tooltip />
        <el-table-column label="开始时间" width="160">
          <template #default="{ row }">{{ fmtDate(row.started_at) }}</template>
        </el-table-column>
        <el-table-column label="耗时" width="80"><template #default="{ row }">{{ duration(row.duration_ms) }}</template></el-table-column>
        <el-table-column prop="total_hosts" label="设备数" width="80" />
        <el-table-column prop="online_hosts" label="在线" width="70" />
        <el-table-column prop="open_ports" label="开放端口" width="90" />
        <el-table-column label="操作" width="140">
          <template #default="{ row }">
            <el-button link type="primary" size="small" @click="rerun(row)">重跑</el-button>
            <el-button link type="danger" size="small" :icon="Trash2" @click="remove(row.id)" />
          </template>
        </el-table-column>
        <template #empty><el-empty description="暂无扫描历史" /></template>
      </el-table>
    </section>

    <section v-if="diff" class="ns-card p-4">
      <div class="mb-3 flex items-center justify-between">
        <div class="flex items-center gap-2">
          <span class="text-sm font-medium">扫描结果对比</span>
          <el-tag size="small" type="success">新增 {{ diff.added.length }}</el-tag>
          <el-tag size="small" type="danger">消失 {{ diff.removed.length }}</el-tag>
          <el-tag size="small" type="warning">变化 {{ diff.changed.length }}</el-tag>
        </div>
        <button class="text-xs ns-muted" @click="diff = null">关闭</button>
      </div>
      <div class="grid gap-3 md:grid-cols-3">
        <div>
          <div class="ns-panel-title mb-1">新增设备</div>
          <div class="mono text-xs space-y-0.5"><div v-for="ip in diff.added" :key="ip">{{ ip }}</div><span v-if="!diff.added.length" class="ns-muted">无</span></div>
        </div>
        <div>
          <div class="ns-panel-title mb-1">消失设备</div>
          <div class="mono text-xs space-y-0.5"><div v-for="ip in diff.removed" :key="ip">{{ ip }}</div><span v-if="!diff.removed.length" class="ns-muted">无</span></div>
        </div>
        <div>
          <div class="ns-panel-title mb-1">信息变化</div>
          <div class="text-xs space-y-1.5">
            <div v-for="c in diff.changed" :key="c.ip" class="mono">
              {{ c.ip }}:
              <span v-for="(v, k) in c.changes" :key="k" class="ns-muted"> {{ k }} {{ v.old ?? '—' }} → {{ v.new ?? '—' }};</span>
            </div>
            <span v-if="!diff.changed.length" class="ns-muted">无</span>
          </div>
        </div>
      </div>
    </section>
  </div>
</template>
