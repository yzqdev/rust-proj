<script setup lang="ts">
import { onMounted, reactive, ref } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Timer, StarFilled, DataLine, Coin } from '@element-plus/icons-vue'
import { invoke } from '../../services/api'
import EmptyState from '../../components/common/EmptyState.vue'
import { useYhStore } from '../../stores/yh'
import { formatInteger } from '../../utils/format'
import type {
  YhRecordRow, YhPagedResult, YhRecordQuery,
} from '../../shared/types/tajiduo'

const yh = useYhStore()
const result = ref<YhPagedResult | null>(null)
const loading = ref(false)
const dialogVisible = ref(false)
const form = reactive({ drawKey: '', name: '', draws: 1, time: '' })
const filter = reactive<YhRecordQuery>({ page: 1, pageSize: 50, sortBy: 'time', sortOrder: 'desc' })

onMounted(async () => {
  await yh.refreshAccounts()
  await load()
})

async function load(): Promise<void> {
  loading.value = true
  try {
    // filter 是 reactive Proxy，展开脱代理后再传 IPC
    result.value = await invoke('yh:queryRecords', { ...filter })
  } finally { loading.value = false }
}

function openEdit(row: YhRecordRow): void {
  Object.assign(form, {
    drawKey: row.drawKey, name: row.name, draws: row.draws, time: row.time,
  })
  dialogVisible.value = true
}

async function save(): Promise<void> {
  if (!form.name || !form.time) { ElMessage.warning('名称和时间不能为空'); return }
  await invoke('yh:updateRecord', {
    drawKey: form.drawKey,
    patch: { name: form.name, draws: form.draws, time: form.time },
  })
  dialogVisible.value = false
  ElMessage.success('已保存（下次刷新会以官方数据为准）')
  await load()
}

async function remove(row: YhRecordRow): Promise<void> {
  try {
    await ElMessageBox.confirm(
      `确认删除「${row.name}」这条出货记录？下次刷新若官方仍有该记录会重新拉回。`,
      '确认删除', { type: 'warning' },
    )
    await invoke('yh:deleteRecord', { drawKey: row.drawKey })
    await load()
  } catch { /* 取消 */ }
}

async function exportCsv(): Promise<void> {
  const file = await invoke('fs:saveFile', {
    title: '导出异环抽卡记录 CSV', defaultName: 'yihuan_records.csv',
    filters: [{ name: 'CSV', extensions: ['csv'] }],
  })
  if (!file) return
  const count = await invoke('yh:exportCsv', { query: { ...filter }, filePath: file })
  ElMessage.success(`已导出 ${count} 条（UTF-8 BOM）`)
}

function resetFilter(): void {
  Object.assign(filter, {
    roleId: '', tab: '', keyword: '', page: 1, sortBy: 'time', sortOrder: 'desc',
  })
  void load()
}

function onSort(arg: { prop: string; order: string | null }): void {
  filter.sortBy = (arg.prop || 'time') as YhRecordQuery['sortBy']
  filter.sortOrder = arg.order === 'ascending' ? 'asc' : 'desc'
  void load()
}
</script>

<template>
  <div class="page-container">
    <div class="records-title"><el-icon><Timer /></el-icon>异环抽卡记录管理</div>

    <div class="app-card filter-toolbar p-4">
      <el-select v-model="filter.roleId" placeholder="全部角色" class="w-40" clearable filterable>
        <el-option
          v-for="a in yh.accounts"
          :key="a.roleId"
          :label="`${a.roleName} · ${a.roleId}`"
          :value="a.roleId"
        />
      </el-select>
      <el-input v-model="filter.tab" placeholder="卡池..." class="w-32" clearable />
      <el-input v-model="filter.keyword" placeholder="搜索名称..." class="w-40" clearable />
      <el-button type="primary" @click="load">刷新</el-button>
      <el-button @click="exportCsv">导出 CSV</el-button>
      <el-button link @click="resetFilter">重置筛选</el-button>
    </div>

    <div v-if="result" class="stat-pills">
      <span class="stat-pill"><el-icon><DataLine /></el-icon>总记录 <b>{{ formatInteger(result.summary.total) }}</b></span>
      <span class="stat-pill pill-5"><el-icon><StarFilled /></el-icon>累计抽数 <b>{{ formatInteger(result.summary.totalDraws) }}</b></span>
      <span class="stat-pill pill-4"><el-icon><Coin /></el-icon>卡池数 <b>{{ result.summary.pools }}</b></span>
      <span class="stat-pill pill-rate">最新出货 <b>{{ result.summary.latestTime ?? '—' }}</b></span>
    </div>

    <div class="app-card overflow-hidden">
      <el-table
        :data="result?.items ?? []"
        v-loading="loading"
        size="small"
        class="records-table"
        @sort-change="onSort"
      >
        <el-table-column prop="name" label="名称" min-width="160" sortable="custom">
          <template #default="{ row }">
            <span>{{ (row as YhRecordRow).name }}</span>
            <el-tag v-if="(row as YhRecordRow).nameSource === 'none'" size="small" type="info" class="ml-1">ID</el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="tab" label="卡池" min-width="120" />
        <el-table-column prop="draws" label="本次抽数" width="100" align="center" sortable="custom" />
        <el-table-column prop="cumulative" label="累计抽数" width="100" align="center" sortable="custom" />
        <el-table-column prop="time" label="出货时间" min-width="160" sortable="custom" />
        <el-table-column label="状态" width="80" align="center">
          <template #default="{ row }">
            <el-tag v-if="(row as YhRecordRow).nearPity" size="small" type="warning">接近保底</el-tag>
            <el-tag v-else-if="(row as YhRecordRow).luckyType === 2" size="small" type="success">极欧</el-tag>
            <span v-else class="text-[var(--app-muted)]">—</span>
          </template>
        </el-table-column>
        <el-table-column label="操作" width="120" fixed="right">
          <template #default="{ row }">
            <el-button link type="primary" @click="openEdit(row as YhRecordRow)">编辑</el-button>
            <el-button link type="danger" @click="remove(row as YhRecordRow)">删除</el-button>
          </template>
        </el-table-column>
      </el-table>
      <div v-if="result && result.items.length === 0 && !loading" class="py-2">
        <EmptyState description="没有符合条件的记录" />
      </div>
      <div class="records-footer">
        <span>当前显示 {{ result?.total ?? 0 }} 条记录</span>
        <el-pagination
          background
          layout="prev, pager, next, total"
          :total="result?.total ?? 0"
          :page-size="filter.pageSize ?? 50"
          v-model:current-page="filter.page"
          @current-change="load"
        />
      </div>
    </div>

    <el-dialog v-model="dialogVisible" title="编辑出货记录" width="480px">
      <el-form :model="form" label-width="90px">
        <el-form-item label="名称"><el-input v-model="form.name" /></el-form-item>
        <el-form-item label="本次抽数"><el-input-number v-model="form.draws" :min="1" /></el-form-item>
        <el-form-item label="出货时间"><el-input v-model="form.time" placeholder="yyyy-MM-dd HH:mm" /></el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="dialogVisible = false">取消</el-button>
        <el-button type="primary" @click="save">保存</el-button>
      </template>
    </el-dialog>
  </div>
</template>
