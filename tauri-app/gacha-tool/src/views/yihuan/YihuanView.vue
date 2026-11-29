<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { invoke } from '../../services/api'
import { useYhStore } from '../../stores/yh'
import EmptyState from '../../components/common/EmptyState.vue'
import type { NormalizedPool } from '../../shared/types/tajiduo'

const yh = useYhStore()
const loginVisible = ref(false)
const phone = ref('')
const code = ref('')
const codeSent = ref(false)
const busy = ref(false)
const activeTab = ref('限定卡池')

onMounted(() => {
  void yh.refreshAccounts().catch((e) => ElMessage.error(String(e)))
  void yh.checkPending()
})

const hasData = computed(() => Boolean(yh.data))

function openLogin(): void {
  phone.value = ''
  code.value = ''
  codeSent.value = false
  void yh.checkPending()
  loginVisible.value = true
}

async function sendCode(): Promise<void> {
  if (!/^1[3-9]\d{9}$/.test(phone.value.replace(/\D/g, ''))) {
    ElMessage.warning('请输入正确的手机号'); return
  }
  busy.value = true
  try {
    await yh.sendCode(phone.value)
    codeSent.value = true
    ElMessage.success('验证码已发送')
  } catch (e) { ElMessage.error(e instanceof Error ? e.message : String(e)) }
  finally { busy.value = false }
}

async function doLogin(): Promise<void> {
  if (!yh.pending) { ElMessage.warning('请先发送验证码'); return }
  busy.value = true
  try {
    await yh.login(yh.pending.sessionId, code.value)
    loginVisible.value = false
    ElMessage.success('登录成功')
  } catch (e) { ElMessage.error(e instanceof Error ? e.message : String(e)) }
  finally { busy.value = false }
}

async function doRefresh(): Promise<void> {
  if (!yh.currentId) { ElMessage.warning('请先选择账号'); return }
  busy.value = true
  try { await yh.refresh(); ElMessage.success('已更新') }
  catch (e) { ElMessage.error(e instanceof Error ? e.message : String(e)) }
  finally { busy.value = false }
}

async function doRemove(): Promise<void> {
  if (!yh.currentAccount) return
  try {
    await ElMessageBox.confirm(`将删除账号 ${yh.currentAccount.phoneMask} 的本地凭证与历史，不可撤销。`, '确认删除', { type: 'warning' })
    await yh.remove(yh.currentAccount.id)
    ElMessage.success('已删除')
  } catch { /* 取消 */ }
}

async function doImportSeed(): Promise<void> {
  if (!yh.currentId) { ElMessage.warning('请先选择账号'); return }
  const file = await invoke('fs:openFile', {
    title: '导入历史记录 JSON（version 2）',
    filters: [{ name: 'JSON', extensions: ['json'] }],
  })
  if (!file) return
  busy.value = true
  try {
    const added = await yh.importSeed(file)
    ElMessage.success(added > 0 ? `导入完成，新增 ${added} 条出货明细` : '导入完成，无新增（记录已存在）')
  } catch (e) { ElMessage.error(e instanceof Error ? e.message : String(e)) }
  finally { busy.value = false }
}

function onAccountChange(id: string): void {
  void yh.select(id).catch((e) => ElMessage.error(String(e)))
}

// 卡池 tab：优先选有数据的第一个
const tabs = computed(() => yh.data?.pools.map((p) => p.tab) ?? [])
function poolFor(tab: string): NormalizedPool | undefined {
  return yh.data?.pools.find((p) => p.tab === tab)
}

function rarityColor(nameSource: string, draws: number, pityMax: number): string {
  if (!pityMax) return 'var(--el-color-primary)'
  const ratio = draws / pityMax
  return ratio < 0.4 ? 'var(--color-success)' : ratio < 0.8 ? '#e6a23c' : '#f04438'
}
</script>

<template>
  <div class="page-container space-y-3">
    <!-- 账号工具栏 -->
    <div class="filter-toolbar">
      <el-button type="primary" @click="openLogin">添加账号</el-button>
      <el-select
        :model-value="yh.currentId"
        class="w-52"
        placeholder="选择账号"
        @update:model-value="onAccountChange"
      >
        <el-option
          v-for="a in yh.accounts"
          :key="a.id"
          :label="`${a.roleName} · ${a.phoneMask}`"
          :value="a.id"
        />
      </el-select>
      <el-button :loading="busy" :disabled="!yh.currentId" @click="doRefresh">刷新抽卡数据</el-button>
      <el-button :loading="busy" :disabled="!yh.currentId" @click="doImportSeed">导入历史记录</el-button>
      <el-button type="danger" plain :disabled="!yh.currentAccount" @click="doRemove">删除账号</el-button>
      <span class="text-xs text-[var(--app-muted)]">
        {{ yh.accounts.length ? `${yh.accounts.length} 个账号` : '尚未添加账号' }}
      </span>
    </div>

    <!-- 滚动期提示 -->
    <div class="app-card p-3 text-xs text-[var(--app-muted)]">
      <el-alert
        type="info"
        :closable="false"
        show-icon
        title="数据说明"
        description="异环官方接口仅保留约 180 天明细，早期出货可能无法拉取；本工具会把每次拉取的明细累积到本地，长期使用即可补全历史。卡池累计抽数以官方为准。"
      />
    </div>

    <div v-if="yh.error" class="app-card p-3">
      <el-alert type="error" :closable="false" :title="yh.error" />
    </div>

    <div v-if="yh.loading" class="app-card p-6"><el-skeleton :rows="8" animated /></div>

    <template v-else-if="hasData && yh.data">
      <!-- 概览卡片 -->
      <div class="app-card p-4">
        <div class="mb-3 flex items-baseline gap-3">
          <span class="text-lg font-semibold text-[var(--app-text)]">{{ yh.data.roleName }}</span>
          <span class="text-xs text-[var(--app-muted)]">Lv{{ yh.data.level }}</span>
          <span v-if="yh.data.luckTitle" class="text-xs text-[var(--el-color-primary)]">{{ yh.data.luckTitle }}</span>
        </div>
        <div class="grid grid-cols-3 gap-3">
          <div class="stat-box">
            <div class="stat-num">{{ yh.data.totalDraw }}</div>
            <div class="stat-label">总抽数</div>
          </div>
          <div class="stat-box">
            <div class="stat-num">{{ yh.data.totalRare }}</div>
            <div class="stat-label">出货数</div>
          </div>
          <div class="stat-box">
            <div class="stat-num">{{ yh.data.totalDetail }}</div>
            <div class="stat-label">历史明细</div>
          </div>
        </div>
      </div>

      <!-- 卡池 tabs -->
      <div class="app-card p-4">
        <el-tabs v-model="activeTab">
          <el-tab-pane v-for="tab in tabs" :key="tab" :label="tab" :name="tab">
            <template v-if="poolFor(tab)">
              <div class="mb-3 flex flex-wrap gap-4 text-xs text-[var(--app-muted)]">
                <span>累计抽数 <b class="text-[var(--app-text)]">{{ poolFor(tab)!.drawCount }}</b></span>
                <span>出货 <b class="text-[var(--app-text)]">{{ poolFor(tab)!.rareCount }}</b></span>
                <span>平均 <b class="text-[var(--app-text)]">{{ poolFor(tab)!.average }}</b></span>
                <span>保底 <b class="text-[var(--app-text)]">{{ poolFor(tab)!.pityMax }}</b></span>
                <span v-if="poolFor(tab)!.historicalOnlyCount" class="text-[var(--el-color-primary)]">
                  含 {{ poolFor(tab)!.historicalOnlyCount }} 条本地历史
                </span>
              </div>
              <el-table :data="poolFor(tab)!.details" size="small" max-height="480">
                <el-table-column label="出货" min-width="140">
                  <template #default="{ row }">
                    <span :style="{ color: rarityColor(row.nameSource, row.draws, row.pityMax) }">
                      {{ row.name }}
                    </span>
                    <el-tag v-if="row.nameSource === 'none'" size="small" type="info" class="ml-1">ID</el-tag>
                  </template>
                </el-table-column>
                <el-table-column prop="draws" label="本次抽数" width="100" align="center" />
                <el-table-column prop="cumulative" label="累计抽数" width="100" align="center" />
                <el-table-column prop="time" label="出货时间" min-width="150" />
                <el-table-column label="状态" width="90" align="center">
                  <template #default="{ row }">
                    <el-tag v-if="row.luckyType" size="small" type="success">欧</el-tag>
                    <span v-else class="text-[var(--app-muted)]">—</span>
                  </template>
                </el-table-column>
              </el-table>
            </template>
          </el-tab-pane>
        </el-tabs>
      </div>
    </template>

    <EmptyState v-else description="添加塔吉多账号后即可查看异环抽卡统计" />

    <!-- 登录弹窗 -->
    <el-dialog v-model="loginVisible" title="添加异环账号" width="440px">
      <div class="space-y-3">
        <p class="text-xs text-[var(--app-muted)]">
          使用塔吉多/完美账号绑定的手机号登录。验证码仅用于向官方接口鉴权，token 加密保存在本机。
        </p>
        <el-input v-model="phone" placeholder="手机号" :disabled="codeSent" maxlength="11" />
        <div class="flex gap-2">
          <el-input v-model="code" placeholder="验证码" maxlength="8" @keyup.enter="doLogin" />
          <el-button :loading="busy" :disabled="codeSent && !!yh.pending?.cooldownSec" @click="sendCode">
            {{ yh.pending?.cooldownSec ? `${yh.pending.cooldownSec}s` : (codeSent ? '重发' : '发送验证码') }}
          </el-button>
        </div>
        <div v-if="yh.pending" class="text-xs text-[var(--app-muted)]">
          会话 {{ yh.pending.phoneMask }} · 剩余 {{ yh.pending.expiresIn }}s
        </div>
      </div>
      <template #footer>
        <el-button @click="loginVisible = false">取消</el-button>
        <el-button type="primary" :loading="busy" :disabled="!codeSent" @click="doLogin">登录</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<style scoped>
.stat-box {
  border-radius: 10px;
  background: var(--app-surface-2);
  padding: 12px 16px;
  text-align: center;
}
.stat-num { font-size: 22px; font-weight: 600; color: var(--app-text); }
.stat-label { margin-top: 4px; font-size: 11px; color: var(--app-muted); }
</style>
