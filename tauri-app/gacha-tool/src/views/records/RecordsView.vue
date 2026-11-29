<script setup lang="ts">
import { onMounted, reactive, ref } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Timer, StarFilled, Star, DataLine, Coin } from '@element-plus/icons-vue'
import { invoke } from '../../services/api'
import EmptyState from '../../components/common/EmptyState.vue'
import { CARD_POOLS } from '../../shared/constants'
import type { GachaRecordRow, PagedResult, RecordQuery } from '../../shared/types/gacha'
import { formatInteger, formatPercent } from '../../utils/format'

const result = ref<PagedResult<GachaRecordRow> | null>(null)
const loading = ref(false)
const dialogVisible = ref(false)
const editing = ref(false)
const form = reactive<GachaRecordRow>({
  id: '', uid: '', cardPoolId: 1, cardPoolType: '角色活动唤取',
  resourceId: 0, qualityLevel: 5, resourceType: '', name: '', count: 1, time: '',
})
const filter = reactive<RecordQuery>({ page: 1, pageSize: 50 })

async function load(): Promise<void> {
  loading.value = true
  try {
    // filter 是 reactive Proxy，IPC 结构化克隆不接受；展开为普通对象再传
    result.value = await invoke('records:query', { ...filter })
  } finally { loading.value = false }
}

onMounted(load)

function openCreate(): void {
  editing.value = false
  Object.assign(form, {
    id: `${Date.now()}`, uid: '', cardPoolId: 1, cardPoolType: '角色活动唤取',
    resourceId: 0, qualityLevel: 5, resourceType: '', name: '', count: 1, time: '',
  })
  dialogVisible.value = true
}

function openEdit(row: GachaRecordRow): void {
  editing.value = true
  Object.assign(form, row)
  dialogVisible.value = true
}

async function save(): Promise<void> {
  if (!form.uid || !form.name || !form.time) { ElMessage.warning('UID、名称和时间不能为空'); return }
  const plain = { ...form }
  if (editing.value) await invoke('records:update', plain)
  else await invoke('records:create', plain)
  dialogVisible.value = false
  await load()
}

async function remove(row: GachaRecordRow): Promise<void> {
  try {
    await ElMessageBox.confirm('删除记录不会修改原始 WWGF JSON 文件，仅删除工具箱数据库中的数据。', '确认删除', { type: 'warning' })
    await invoke('records:delete', { id: row.id })
    await load()
  } catch { /* 用户取消 */ }
}

async function exportCsv(): Promise<void> {
  const file = await invoke('fs:saveFile', {
    title: '导出 CSV', defaultName: 'gacha_records.csv',
    filters: [{ name: 'CSV', extensions: ['csv'] }],
  })
  if (!file) return
  await invoke('records:exportCsv', { filePath: file, query: { ...filter } })
  ElMessage.success('CSV 已导出（UTF-8 BOM）')
}

function resetFilter(): void {
  Object.assign(filter, { uid: '', cardPoolId: undefined, qualityLevel: undefined, keyword: '', page: 1 })
  void load()
}

function stars(level: number): string {
  return '★'.repeat(Math.min(5, Math.max(1, level)))
}
function starClass(level: number): string {
  return level === 5 ? 'stars-5' : level === 4 ? 'stars-4' : level === 3 ? 'stars-3' : ''
}
</script>

<template>
  <div class="page-container">
    <div class="records-title"><el-icon><Timer /></el-icon>抽卡记录管理</div>

    <!-- 筛选工具栏 -->
    <div class="app-card filter-toolbar p-4">
      <el-select v-model="filter.uid" placeholder="UID" class="w-36" clearable filterable>
        <el-option v-for="u in Array.from(new Set(result?.items?.map((r) => r.uid) ?? []))" :key="u" :label="u" :value="u" />
      </el-select>
      <el-select v-model="filter.cardPoolId" placeholder="全部卡池" class="w-36" clearable>
        <el-option v-for="p in CARD_POOLS" :key="p.cardPoolId" :label="p.cardPoolType" :value="p.cardPoolId" />
      </el-select>
      <el-select v-model="filter.qualityLevel" placeholder="全部星级" class="w-28" clearable>
        <el-option :value="5" label="五星" /><el-option :value="4" label="四星" /><el-option :value="3" label="三星" />
      </el-select>
      <el-input v-model="filter.keyword" placeholder="搜索名称..." class="w-40" clearable />
      <el-button type="primary" @click="load">刷新</el-button>
      <el-button @click="openCreate">新增</el-button>
      <el-button @click="exportCsv">导出 CSV</el-button>
      <el-button link @click="resetFilter">重置筛选</el-button>
    </div>

    <!-- 胶囊统计条 -->
    <div v-if="result" class="stat-pills">
      <span class="stat-pill"><el-icon><DataLine /></el-icon>总记录 <b>{{ formatInteger(result.summary.total) }}</b></span>
      <span class="stat-pill pill-5"><el-icon><StarFilled /></el-icon>五星 <b>{{ formatInteger(result.summary.fiveStar) }}</b></span>
      <span class="stat-pill pill-4"><el-icon><Star /></el-icon>四星 <b>{{ formatInteger(result.summary.fourStar) }}</b></span>
      <span class="stat-pill pill-3"><el-icon><Star /></el-icon>三星 <b>{{ formatInteger(result.summary.threeStar) }}</b></span>
      <span class="stat-pill pill-rate"><el-icon><Coin /></el-icon>五星占比 <b>{{ formatPercent(result.summary.fiveStarRate) }}</b></span>
    </div>

    <!-- 记录表 -->
    <div class="app-card overflow-hidden">
      <el-table :data="result?.items ?? []" v-loading="loading" size="small" class="records-table" @sort-change="(arg: { prop: string; order: string | null }) => { filter.sortBy = (arg.prop || 'time') as RecordQuery['sortBy']; filter.sortOrder = arg.order === 'ascending' ? 'asc' : 'desc'; load() }">
        <el-table-column label="星级" width="90" sortable="custom" prop="qualityLevel">
          <template #default="{ row }">
            <span class="stars" :class="starClass((row as GachaRecordRow).qualityLevel)">{{ stars((row as GachaRecordRow).qualityLevel) }}</span>
          </template>
        </el-table-column>
        <el-table-column prop="name" label="名称" min-width="200" sortable="custom" />
        <el-table-column prop="cardPoolType" label="卡池" min-width="150" sortable="custom" />
        <el-table-column prop="resourceType" label="资源类型" width="100" />
        <el-table-column prop="uid" label="UID" width="140" sortable="custom" />
        <el-table-column prop="time" label="时间" min-width="170" sortable="custom" />
        <el-table-column label="操作" width="120" fixed="right">
          <template #default="{ row }">
            <el-button link type="primary" @click="openEdit(row as GachaRecordRow)">编辑</el-button>
            <el-button link type="danger" @click="remove(row as GachaRecordRow)">删除</el-button>
          </template>
        </el-table-column>
      </el-table>
      <div v-if="result && result.items.length === 0 && !loading" class="py-2"><EmptyState description="没有符合条件的记录" /></div>
      <div class="records-footer">
        <span>当前显示 {{ result?.total ?? 0 }} 条记录</span>
        <el-pagination background layout="prev, pager, next, total" :total="result?.total ?? 0" :page-size="filter.pageSize ?? 50" v-model:current-page="filter.page" @current-change="load" />
      </div>
    </div>

    <el-dialog v-model="dialogVisible" :title="editing ? '编辑记录' : '新增记录'" width="560px">
      <el-form :model="form" label-width="90px">
        <el-form-item label="UID"><el-input v-model="form.uid" /></el-form-item>
        <el-form-item label="卡池">
          <el-select v-model="form.cardPoolId" @change="form.cardPoolType = CARD_POOLS.find(p => p.cardPoolId === form.cardPoolId)?.cardPoolType ?? ''">
            <el-option v-for="p in CARD_POOLS" :key="p.cardPoolId" :label="p.cardPoolType" :value="p.cardPoolId" />
          </el-select>
        </el-form-item>
        <el-form-item label="名称"><el-input v-model="form.name" /></el-form-item>
        <el-form-item label="星级"><el-input-number v-model="form.qualityLevel" :min="1" :max="5" /></el-form-item>
        <el-form-item label="资源类型"><el-input v-model="form.resourceType" /></el-form-item>
        <el-form-item label="时间"><el-input v-model="form.time" placeholder="yyyy-MM-dd HH:mm:ss" /></el-form-item>
        <el-form-item label="资源 ID"><el-input-number v-model="form.resourceId" /></el-form-item>
        <el-form-item label="数量"><el-input-number v-model="form.count" :min="1" /></el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="dialogVisible = false">取消</el-button>
        <el-button type="primary" @click="save">保存</el-button>
      </template>
    </el-dialog>
  </div>
</template>
