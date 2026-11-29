import { defineStore } from "pinia";
import { ref } from "vue";
import { api, type DocInfo, type NodeDto } from "@/api";

export interface DocTab {
  id: number;
  title: string;
  isRegion: boolean;
  canSave: boolean;
}

export const useDocsStore = defineStore("docs", () => {
  const tabs = ref<DocTab[]>([]);
  const activeId = ref<number | null>(null);
  /** bump to force the tree to reload */
  const refreshTick = ref(0);
  /** currently selected node (for the detail pane) */
  const selected = ref<NodeDto | null>(null);

  function addDoc(
    info: Pick<DocInfo, "id" | "title" | "is_region" | "can_save">,
  ): void {
    if (!tabs.value.some((t) => t.id === info.id)) {
      tabs.value.push({
        id: info.id,
        title: info.title,
        isRegion: info.is_region,
        canSave: info.can_save,
      });
    }
    activeId.value = info.id;
    selected.value = null;
  }

  async function refresh(): Promise<void> {
    refreshTick.value++;
    if (activeId.value !== null) {
      try {
        const info = await api.getDocInfo(activeId.value);
        const tab = tabs.value.find((t) => t.id === info.id);
        if (tab) {
          tab.title = info.title;
          tab.canSave = info.can_save;
          tab.isRegion = info.is_region;
        }
      } catch {
        // document may have been closed
      }
    }
  }

  function markSelected(node: NodeDto | null): void {
    selected.value = node;
  }

  async function closeDoc(id: number): Promise<void> {
    const idx = tabs.value.findIndex((t) => t.id === id);
    if (idx >= 0) tabs.value.splice(idx, 1);
    if (activeId.value === id) {
      activeId.value = tabs.value[idx]?.id ?? tabs.value[idx - 1]?.id ?? null;
      selected.value = null;
    }
    await api.closeDocument(id);
    refresh();
  }

  return { tabs, activeId, refreshTick, selected, addDoc, refresh, markSelected, closeDoc };
});
