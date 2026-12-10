<script setup lang="ts">
import { computed } from 'vue';
import { Network, RefreshCw } from 'lucide-vue-next';
import { useAppStore } from '@/stores/app';
import type { InterfaceKind, NetworkInterfaceInfo } from '@/types';

const app = useAppStore();
const kindLabel: Record<InterfaceKind, string> = {
  physical: '物理网卡', virtual: '虚拟网卡', vpn: 'VPN/虚拟适配器',
  loopback: '回环接口', unknown: '未知类型',
};
const kindType: Record<InterfaceKind, 'success' | 'info' | 'warning' | 'danger'> = {
  physical: 'success', virtual: 'info', vpn: 'warning', loopback: 'danger', unknown: 'info',
};
const selected = computed(() => app.activeInterface);
</script>

<template>
  <div class="space-y-3">
    <section class="ns-card flex items-center justify-between p-4">
      <div class="flex items-center gap-2">
        <el-icon class="text-[var(--ns-primary)]"><Network /></el-icon>
        <div>
          <h1 class="text-sm font-semibold">网络接口</h1>
          <p class="mt-0.5 text-xs ns-muted">选择用于扫描的网卡。默认不扫描回环、VPN 与虚拟网卡。</p>
        </div>
      </div>
      <div class="flex items-center gap-2">
        <el-button size="small" :icon="RefreshCw" @click="app.refreshInterfaces()">刷新</el-button>
        <el-tag v-if="app.isAdmin" type="success" size="small">管理员权限</el-tag>
        <el-tag v-else type="warning" size="small">普通权限</el-tag>
      </div>
    </section>

    <section class="grid gap-3 xl:grid-cols-3">
      <div class="ns-card p-4 xl:col-span-2">
        <el-table :data="app.interfaces" size="small" border max-height="520"
          :row-class-name="({ row }: { row: NetworkInterfaceInfo }) => row.name === app.selectedInterface ? 'current-row' : ''"
          @row-click="(row: NetworkInterfaceInfo) => app.selectedInterface = row.name">
          <el-table-column label="网卡" min-width="180">
            <template #default="{ row }">
              <div class="font-medium">{{ row.description || row.name }}</div>
              <div class="mono text-[11px] ns-muted">{{ row.name }}</div>
            </template>
          </el-table-column>
          <el-table-column label="类型" width="130">
            <template #default="{ row }: { row: NetworkInterfaceInfo }"><el-tag size="small" :type="kindType[row.kind]">{{ kindLabel[row.kind] }}</el-tag></template>
          </el-table-column>
          <el-table-column label="IPv4" width="140">
            <template #default="{ row }"><span class="mono">{{ row.ipv4.join(', ') || '—' }}</span></template>
          </el-table-column>
          <el-table-column label="子网掩码" width="130">
            <template #default="{ row }"><span class="mono">{{ row.netmask ?? '—' }}</span></template>
          </el-table-column>
          <el-table-column label="网关" width="130">
            <template #default="{ row }"><span class="mono">{{ row.gateway ?? '—' }}</span></template>
          </el-table-column>
          <el-table-column label="MAC" width="155">
            <template #default="{ row }"><span class="mono">{{ row.mac ?? '—' }}</span></template>
          </el-table-column>
          <el-table-column label="状态" width="90">
            <template #default="{ row }">
              <span class="inline-flex items-center gap-1">
                <i class="ns-status-dot" :class="row.oper_status === 'up' ? 'ns-dot-up' : 'ns-dot-down'" />
                {{ row.oper_status }}
              </span>
            </template>
          </el-table-column>
        </el-table>
      </div>

      <div class="ns-card h-fit p-4">
        <div class="ns-panel-title mb-3">扫描接口详情</div>
        <template v-if="selected">
          <el-descriptions :column="1" border size="small">
            <el-descriptions-item label="名称">{{ selected.description }}</el-descriptions-item>
            <el-descriptions-item label="IPv4"><span class="mono">{{ selected.ipv4.join(', ') || '—' }}</span></el-descriptions-item>
            <el-descriptions-item label="IPv6"><span class="mono text-[11px]">{{ selected.ipv6.join(', ') || '—' }}</span></el-descriptions-item>
            <el-descriptions-item label="CIDR">
              <span class="mono">{{ selected.cidr ?? '无法生成' }}</span>
              <el-button v-if="selected.cidr" link size="small" type="primary"
                @click="app.toast('info', `可在工作台使用：${selected.cidr}`)">使用</el-button>
            </el-descriptions-item>
            <el-descriptions-item label="DNS">{{ selected.dns_servers.join(', ') || '—' }}</el-descriptions-item>
            <el-descriptions-item label="速率">{{ selected.speed_mbps ? `${selected.speed_mbps} Mbps` : '—' }}</el-descriptions-item>
          </el-descriptions>
          <el-alert v-if="selected.kind !== 'physical'" class="mt-3" type="warning" :closable="false"
            title="当前选择的不是物理网卡，扫描结果可能包含虚拟网络地址。" />
        </template>
        <el-empty v-else description="未选择接口" />
      </div>
    </section>
  </div>
</template>
