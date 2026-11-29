<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { invoke } from '../../services/api'
import { useAppStore } from '../../stores/app'
import { useGachaStore } from '../../stores/gacha'
import GachaStatsPanel from '../../components/gacha/GachaStatsPanel.vue'
import EmptyState from '../../components/common/EmptyState.vue'
import { CARD_POOLS } from '../../shared/constants'
import type { GachaUrlEntry } from '../../shared/types/gacha'

const appStore = useAppStore()
const gachaStore = useGachaStore()
const candidates = ref<GachaUrlEntry[]>([])
const pickerVisible = ref(false)
const busy = ref(false)

onMounted(() => {
  void gachaStore.refreshAll()
  // Wails 原生文件拖放：WM_DROPFILES 给出完整路径
  window.api.on('event:fileDrop', (paths) => { void onDropFile(paths) })
})

async function detectAndFetch(): Promise<void> {
  busy.value = true
  try {
    const entries = await invoke('gacha:parseUrls')
    if (!entries.length) {
      ElMessage.warning('未在游戏日志中找到抽卡链接，请确认游戏路径')
      return
    }
    candidates.value = entries
    pickerVisible.value = true
  } finally { busy.value = false }
}

async function chooseCandidate(entry: GachaUrlEntry): Promise<void> {
  busy.value = true
  try {
    // 表格行 entry 是 Vue 深层响应式代理，IPC 结构化克隆不接受 proxy；
    // JSON 序列化可彻底脱去所有嵌套代理（entry 全为原始值，无函数/循环引用）
    const plain = JSON.parse(JSON.stringify(entry)) as GachaUrlEntry
    await invoke('gacha:saveUrl', { uid: plain.playerId, entry: plain })
    await invoke('gacha:fetch', { uid: plain.playerId })
    pickerVisible.value = false
    await gachaStore.refreshAll()
    ElMessage.success('抽卡记录已更新')
  } finally { busy.value = false }
}

async function updateRecords(force: boolean): Promise<void> {
  if (!gachaStore.currentUid) { ElMessage.warning('请先选择 UID'); return }
  busy.value = true
  try {
    await invoke('gacha:fetch', { uid: gachaStore.currentUid, force })
    await gachaStore.refreshAll()
  } finally { busy.value = false }
}

async function copyLink(): Promise<void> {
  if (!gachaStore.currentUid) return
  try {
    const url = await invoke('gacha:copyUrl', { uid: gachaStore.currentUid })
    await invoke('system:clipboardWrite', { text: url })
    ElMessage.success('抽卡链接已复制')
  } catch (e) { ElMessage.error(e instanceof Error ? e.message : String(e)) }
}

async function openOfficial(): Promise<void> {
  if (!gachaStore.currentUid) return
  try {
    const url = await invoke('gacha:copyUrl', { uid: gachaStore.currentUid })
    await invoke('window:openGachaWeb', { url })
  } catch (e) { ElMessage.error(e instanceof Error ? e.message : String(e)) }
}

async function onDropFile(paths: string[]): Promise<void> {
  const path = paths[0]
  try {
    const result = await invoke('gacha:importWwgf', { filePath: path })
    await gachaStore.refreshAll()
    ElMessage.success(`拖放导入 ${result.imported} 条，跳过 ${result.skipped} 条`)
  } catch (e) { ElMessage.error(e instanceof Error ? e.message : String(e)) }
}

async function importWwgf(): Promise<void> {
  const file = await invoke('fs:openFile', {
    title: '导入 WWGF JSON',
    filters: [{ name: 'WWGF JSON', extensions: ['json'] }],
  })
  if (!file) return
  try {
    const result = await invoke('gacha:importWwgf', { filePath: file })
    await gachaStore.refreshAll()
    ElMessage.success(`导入 ${result.imported} 条，跳过 ${result.skipped} 条`)
  } catch (e) { ElMessage.error(e instanceof Error ? e.message : String(e)) }
}

async function exportWwgf(): Promise<void> {
  if (!gachaStore.currentUid) return
  const file = await invoke('fs:saveFile', {
    title: '导出 WWGF JSON',
    defaultName: `${gachaStore.currentUid}.json`,
    filters: [{ name: 'WWGF JSON', extensions: ['json'] }],
  })
  if (!file) return
  await invoke('gacha:exportWwgf', { uid: gachaStore.currentUid, filePath: file })
  ElMessage.success('导出完成')
}

async function clearRecords(): Promise<void> {
  if (!gachaStore.currentUid) return
  try {
    await ElMessageBox.confirm('将删除该 UID 的全部本地抽卡记录，此操作不可撤销。', '确认清空', { type: 'warning' })
    await invoke('gacha:clearRecords', { uid: gachaStore.currentUid, clearLink: false })
    await gachaStore.refreshAll()
  } catch { /* 用户取消 */ }
}

async function backupDb(): Promise<void> {
  await invoke('gacha:backupDb')
  ElMessage.success('数据库已备份')
}

const currentPoolName = computed(() =>
  CARD_POOLS.find((p) => p.cardPoolId === gachaStore.currentPoolId)?.cardPoolType ?? '未知卡池')
</script>

<template>
  <div class="page-container space-y-3" data-file-drop-target="true">
    <!-- 顶部紧凑工具栏 -->
    <div class="filter-toolbar">
      <el-button type="primary" :loading="busy" @click="detectAndFetch">获取抽卡记录</el-button>
      <el-button :loading="busy" @click="importWwgf">导入记录[CN]</el-button>
      <el-button :loading="busy" @click="exportWwgf">导出记录[CN]</el-button>
      <el-button @click="backupDb">备份数据库</el-button>
      <el-select v-model="gachaStore.currentUid" class="w-40" @change="gachaStore.refreshStats()">
        <el-option v-for="item in gachaStore.uids" :key="item.uid" :label="item.uid" :value="item.uid" />
      </el-select>
    </div>
    <!-- 次级操作（保留全部现有功能入口） -->
    <div class="filter-toolbar">
      <el-button size="small" :loading="busy" @click="updateRecords(false)">更新</el-button>
      <el-button size="small" :loading="busy" @click="updateRecords(true)">完全覆盖</el-button>
      <el-button size="small" @click="copyLink">复制链接</el-button>
      <el-button size="small" @click="openOfficial">官方记录页</el-button>
      <el-button size="small" type="danger" plain @click="clearRecords">清空</el-button>
    </div>
    <!-- 状态行 -->
    <div class="text-xs text-[var(--app-muted)]">
      状态: {{ busy ? '正在操作…' : '等待操作' }}
      <span class="ml-3">当前卡池：{{ currentPoolName }}</span>
      <span class="ml-3">可将 WWGF JSON 拖放到此页导入</span>
    </div>

    <div v-if="gachaStore.loading" class="app-card p-6"><el-skeleton :rows="8" animated /></div>
    <GachaStatsPanel v-else-if="gachaStore.stats" :stats="gachaStore.stats" />
    <EmptyState v-else description="暂无抽卡记录，请先获取记录" />

    <el-dialog v-model="pickerVisible" title="选择要保存的 UID" width="640px">
      <p class="mb-3 text-xs text-[var(--app-muted)]">在游戏日志中发现以下抽卡链接，选择一条保存到本地并开始获取记录。</p>
      <el-table :data="candidates" size="small" max-height="320">
        <el-table-column prop="playerId" label="UID" width="120" />
        <el-table-column prop="resourcesId" label="资源 ID" min-width="140" show-overflow-tooltip />
        <el-table-column label="操作" width="72" align="center">
          <template #default="{ row }"><el-button link type="primary" size="small" @click="chooseCandidate(row as GachaUrlEntry)">选择</el-button></template>
        </el-table-column>
      </el-table>
    </el-dialog>
  </div>
</template>
