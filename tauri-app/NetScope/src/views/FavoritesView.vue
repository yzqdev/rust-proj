<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { Star, Search } from 'lucide-vue-next';
import { api } from '@/services/tauri';
import { useAppStore } from '@/stores/app';
import type { Device } from '@/types';

const app = useAppStore();
const ips = ref<string[]>([]);
const devices = ref<Device[]>([]);
const keyword = ref('');
const loading = ref(false);

async function load() {
  loading.value = true;
  try {
    ips.value = await api.listFavorites();
    const cache = new Map<string, Device>();
    await Promise.all(ips.value.map(async (ip) => {
      try {
        const note = await api.getNote(ip);
        cache.set(ip, { ip, note } as Device);
      } catch { /* 忽略 */ }
    }));
    devices.value = ips.value.map((ip) => cache.get(ip) ?? ({ ip } as Device));
  } catch (e) { app.toast('error', app.messageOf(e)); }
  finally { loading.value = false; }
}
onMounted(load);

const filtered = () => devices.value.filter((d) =>
  !keyword.value || d.ip.includes(keyword.value) || (d.note ?? '').includes(keyword.value),
);

async function remove(ip: string) {
  await api.setFavorite(ip, null, null, false);
  await load();
  app.toast('success', '已取消收藏');
}
</script>

<template>
  <div class="space-y-3">
    <section class="ns-card flex items-center justify-between p-4">
      <div class="flex items-center gap-2">
        <el-icon class="text-[var(--ns-warning)]"><Star /></el-icon>
        <div>
          <h1 class="text-sm font-semibold">收藏设备</h1>
          <p class="text-xs ns-muted">收藏的设备 IP 与备注保存在本地数据库。</p>
        </div>
      </div>
      <div class="flex gap-2">
        <el-input v-model="keyword" placeholder="搜索 IP / 备注" clearable class="w-56" size="small" :prefix-icon="Search" />
        <el-button size="small" @click="load">刷新</el-button>
      </div>
    </section>
    <section class="ns-card">
      <el-table :data="filtered()" size="small" border max-height="560" empty-text="尚无收藏设备">
        <el-table-column prop="ip" label="IP 地址" width="160">
          <template #default="{ row }"><span class="mono">{{ row.ip }}</span></template>
        </el-table-column>
        <el-table-column prop="hostname" label="主机名" min-width="160">
          <template #default="{ row }">{{ row.hostname ?? '—' }}</template>
        </el-table-column>
        <el-table-column prop="note" label="备注" min-width="240">
          <template #default="{ row }">{{ row.note || '—' }}</template>
        </el-table-column>
        <el-table-column label="操作" width="100">
          <template #default="{ row }"><el-button link type="danger" size="small" @click="remove(row.ip)">移除</el-button></template>
        </el-table-column>
      </el-table>
    </section>
  </div>
</template>
