import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { invoke } from '../services/api'
import type { GachaStatistics, UidSummary } from '../shared/types/gacha'

export const useGachaStore = defineStore('gacha', () => {
  const uids = ref<UidSummary[]>([])
  const currentUid = ref('')
  const currentPoolId = ref(1)
  const stats = ref<GachaStatistics | null>(null)
  const loading = ref(false)

  const currentSummary = computed(() => uids.value.find((u) => u.uid === currentUid.value) ?? null)

  async function refreshUids(): Promise<void> {
    uids.value = await invoke('gacha:listUids')
    if (!uids.value.some((u) => u.uid === currentUid.value)) {
      currentUid.value = uids.value[0]?.uid ?? ''
    }
  }

  async function selectUid(uid: string): Promise<void> {
    currentUid.value = uid
    await refreshStats()
  }

  async function refreshStats(): Promise<void> {
    if (!currentUid.value) { stats.value = null; return }
    loading.value = true
    try {
      stats.value = await invoke('gacha:getStats', { uid: currentUid.value, cardPoolId: currentPoolId.value })
    } finally {
      loading.value = false
    }
  }

  async function refreshAll(): Promise<void> {
    await refreshUids()
    await refreshStats()
  }

  return {
    uids, currentUid, currentPoolId, stats, loading, currentSummary,
    refreshUids, selectUid, refreshStats, refreshAll,
  }
})
