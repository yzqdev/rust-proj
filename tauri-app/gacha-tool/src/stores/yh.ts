import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { invoke } from '../services/api'
import type {
  AccountSummary, AuthSessionInfo, NormalizedGacha,
} from '../shared/types/tajiduo'

/** 异环（塔吉多接口）状态：与鸣潮 gachaStore 完全独立 */
export const useYhStore = defineStore('yh', () => {
  const accounts = ref<AccountSummary[]>([])
  const currentId = ref('')
  const data = ref<NormalizedGacha | null>(null)
  const pending = ref<AuthSessionInfo | null>(null)
  const loading = ref(false)
  const error = ref('')

  const currentAccount = computed(() => accounts.value.find((a) => a.id === currentId.value) ?? null)

  async function refreshAccounts(): Promise<void> {
    accounts.value = await invoke('yh:listAccounts')
    if (!accounts.value.some((a) => a.id === currentId.value)) {
      currentId.value = accounts.value[0]?.id ?? ''
    }
    // 已有选中账号时从本地历史恢复显示（不联网）
    await loadLocal()
  }

  async function checkPending(): Promise<void> {
    pending.value = await invoke('yh:pendingAuth')
  }

  async function sendCode(phone: string, force = false): Promise<void> {
    error.value = ''
    pending.value = await invoke('yh:sendCode', { phone, force })
  }

  async function login(sessionId: string, code: string): Promise<void> {
    error.value = ''
    const account = await invoke('yh:login', { sessionId, code })
    pending.value = null
    await refreshAccounts()
    currentId.value = account.id
    await refresh()
  }

  async function remove(id: string): Promise<void> {
    await invoke('yh:removeAccount', { id })
    if (currentId.value === id) { currentId.value = ''; data.value = null }
    await refreshAccounts()
  }

  async function refresh(): Promise<void> {
    if (!currentId.value) { data.value = null; return }
    loading.value = true
    error.value = ''
    try {
      data.value = await invoke('yh:refresh', { accountId: currentId.value })
    } catch (e) {
      error.value = e instanceof Error ? e.message : String(e)
      throw e
    } finally {
      loading.value = false
    }
  }

  /** 从本地数据库加载已累积的历史（不联网），进页面默认显示用 */
  async function loadLocal(): Promise<void> {
    if (!currentId.value) { data.value = null; return }
    error.value = ''
    try {
      data.value = await invoke('yh:loadLocal', { accountId: currentId.value })
    } catch (e) {
      error.value = e instanceof Error ? e.message : String(e)
    }
  }

  async function select(id: string): Promise<void> {
    currentId.value = id
    await loadLocal()
  }

  /** 导入外部历史（如小黑盒导出的更全记录）并刷新显示 */
  async function importSeed(filePath: string): Promise<number> {
    if (!currentId.value) throw new Error('请先选择账号')
    const { added } = await invoke('yh:importSeed', { accountId: currentId.value, filePath })
    await refresh()
    return added
  }

  return {
    accounts, currentId, data, pending, loading, error, currentAccount,
    refreshAccounts, checkPending, sendCode, login, remove, refresh, loadLocal, select, importSeed,
  }
})
