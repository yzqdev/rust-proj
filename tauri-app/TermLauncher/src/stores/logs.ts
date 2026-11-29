import { defineStore } from "pinia";
import { ref } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { api } from "../api";
import { LOG_EVENT } from "../lib/constants";
import type { LogEntry } from "../types";

const MAX_ENTRIES = 500;

export const useLogStore = defineStore("logs", () => {
  const entries = ref<LogEntry[]>([]);
  const initialized = ref(false);
  let unlisten: UnlistenFn | null = null;

  function pushLive(entry: LogEntry) {
    if (entries.value.some((item) => item.seq === entry.seq)) {
      return;
    }

    const last = entries.value[entries.value.length - 1];
    if (!last || entry.seq > last.seq) {
      entries.value.push(entry);
    } else {
      const index = entries.value.findIndex((item) => item.seq > entry.seq);
      entries.value.splice(index < 0 ? entries.value.length : index, 0, entry);
    }

    if (entries.value.length > MAX_ENTRIES) {
      entries.value.splice(0, entries.value.length - MAX_ENTRIES);
    }
  }

  async function init() {
    if (initialized.value) {
      return;
    }

    initialized.value = true;
    unlisten = await listen<LogEntry>(LOG_EVENT, (event) => {
      pushLive(event.payload);
    });

    const history = await api.getLogs();
    const merged = new Map<number, LogEntry>();

    for (const entry of [...history, ...entries.value]) {
      merged.set(entry.seq, entry);
    }

    entries.value = [...merged.values()]
      .sort((a, b) => a.seq - b.seq)
      .slice(-MAX_ENTRIES);
  }

  async function clear() {
    await api.clearLogs();
    entries.value = [];
  }

  function dispose() {
    unlisten?.();
    unlisten = null;
    initialized.value = false;
  }

  return { entries, initialized, init, clear, dispose };
});
