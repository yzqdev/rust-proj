# Vue 3 集成

## 一、创建与接入

官方模板已经包含 Vue + Vite + TypeScript。手动接入：

```powershell
pnpm add vue vue-router pinia
pnpm add -D @vitejs/plugin-vue typescript vue-tsc
```

`vite.config.ts` 注册 `vue()` 插件，`tsconfig.json` 保持 strict。

## 二、`<script setup>` 与 Composition API

```vue
<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { listNotes, type NoteDto } from "@/api/notes";

const notes = ref<NoteDto[]>([]);
const keyword = ref("");
const loading = ref(false);
const error = ref<string | null>(null);

const filtered = computed(() =>
  notes.value.filter((note) => note.title.toLowerCase().includes(keyword.value.toLowerCase())),
);

async function load() {
  loading.value = true;
  error.value = null;
  try {
    notes.value = await listNotes();
  } catch (e) {
    error.value = e instanceof Error ? e.message : String(e);
  } finally {
    loading.value = false;
  }
}

onMounted(load);
</script>

<template>
  <div class="p-4">
    <input v-model="keyword" class="border px-2 py-1" placeholder="搜索" />
    <p v-if="loading">加载中…</p>
    <p v-else-if="error" class="text-red-500">{{ error }}</p>
    <ul v-else>
      <li v-for="note in filtered" :key="note.id">{{ note.title }}</li>
    </ul>
  </div>
</template>
```

## 三、暴露给父组件（defineExpose）

`<script setup>` 默认封闭；父组件需要调用子组件方法时：

```ts
// 子组件
defineExpose({ reload: load });

// 父组件
const editor = ref<InstanceType<typeof NoteEditor>>();
editor.value?.reload();
```

## 四、Provide / Inject

```ts
// 祖先
provide("settings", settings);

// 后代
const settings = inject<Settings>("settings");
```

适合主题、当前项目等跨层数据；业务数据优先放 Pinia，避免隐式依赖。

## 五、组合式函数（Composables）

把可复用逻辑抽成 `useXxx`：

```ts
// src/composables/useBackendEvent.ts
import { onMounted, onUnmounted, ref } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export function useBackendEvent<T>(event: string, initial: T) {
  const data = ref<T>(initial) as { value: T };
  let unlisten: UnlistenFn | undefined;

  onMounted(async () => {
    unlisten = await listen<T>(event, (e) => {
      data.value = e.payload;
    });
  });

  onUnmounted(() => {
    unlisten?.();
    unlisten = undefined;
  });

  return { data };
}
```

```ts
const { data: syncState } = useBackendEvent<SyncState>("sync-state", {
  syncing: false,
  pending: 0,
});
```

注意 `listen` 的异步建立与组件卸载竞态：如果组件在 `listen` 完成前卸载，应该在 `onUnmounted` 中设置标志，完成后立即取消。

## 六、Pinia

```ts
// src/stores/notes.ts
import { defineStore } from "pinia";
import { ref } from "vue";
import { listNotes, type NoteDto } from "@/api/notes";

export const useNotesStore = defineStore("notes", () => {
  const items = ref<NoteDto[]>([]);
  const loading = ref(false);
  const error = ref<string | null>(null);

  async function refresh() {
    loading.value = true;
    error.value = null;
    try {
      items.value = await listNotes();
    } catch (e) {
      error.value = e instanceof Error ? e.message : String(e);
    } finally {
      loading.value = false;
    }
  }

  return { items, loading, error, refresh };
});
```

组件：

```ts
const store = useNotesStore();
onMounted(store.refresh);
```

多窗口场景：每个窗口是独立 JS 上下文，Pinia 状态不共享；通过后端事件同步。

## 七、Vue Router

```ts
// src/router/index.ts
import { createRouter, createWebHashHistory } from "vue-router";

export const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    { path: "/", component: () => import("@/views/HomeView.vue") },
    { path: "/settings", component: () => import("@/views/SettingsView.vue") },
  ],
});
```

- 桌面应用首选 hash 路由。
- 多窗口可用 `index.html#/settings` 指定初始页面。
- 路由懒加载能减小首屏包体积。

## 八、VueUse

常用：

- `useEventListener`、`useResizeObserver`、`useLocalStorage`、`useDebounceFn`、`useDark`。
- `useDark` 可与 Tailwind/Element Plus 的 `html.dark` 约定配合。
- 不要用 `useLocalStorage` 存关键业务数据；它仍是浏览器存储，清缓存会丢。

## 九、组件封装

- Props 用 `defineProps<{ ... }>()`，事件用 `defineEmits<{ ... }>()`。
- 复杂表格组件把"数据获取"留给页面，组件只负责展示与交互。
- 弹窗/抽屉与后端命令解耦，通过 emit 事件让页面决定是否调用命令。
- 避免在多个组件里重复 `invoke` 同一命令；抽到 `api/` 或 store。

## 十、测试

Vitest + Vue Test Utils：

```ts
import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";
import NoteList from "@/components/NoteList.vue";

describe("NoteList", () => {
  it("renders titles", () => {
    const wrapper = mount(NoteList, {
      props: { notes: [{ id: "1", title: "A", updatedAt: 0 }] },
    });
    expect(wrapper.text()).toContain("A");
  });
});
```

需要 mock Tauri API 时，在测试 setup 中 mock `@tauri-apps/api/core`，不要让测试真的调用 WebView。
