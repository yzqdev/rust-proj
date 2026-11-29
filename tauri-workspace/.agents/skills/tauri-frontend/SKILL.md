---
name: tauri-frontend
description: Tauri 2 前端体系：TypeScript、Vue 3、React、Vite、pnpm、Tailwind CSS 4、Element Plus 与桌面布局。当需要搭建或调整前端工程、设计 IPC 调用层、管理前端状态、配置 Vite/Tailwind、实现暗色主题或自定义标题栏界面时使用。
---

# 前端技术体系

## Overview

Tauri 前端就是运行在系统 WebView 里的 Web 应用，但有两个额外约束：

1. **没有 Node.js 运行时**：不能用 `fs`、`path`、`child_process` 等 Node API；文件与系统能力必须通过 Tauri 命令或插件。
2. **打包后是静态资源**：不能依赖开发服务器、CDN 或服务端渲染。

前端工程的目标是：界面清晰、IPC 调用集中、状态可预测、构建产物小。

## 技术基线

| 技术 | 建议 | 说明 |
|---|---|---|
| TypeScript | 启用 strict | IPC 类型、组件 Props、配置都能受益 |
| Vue 3 | Composition API + `<script setup>` | 与 Element Plus 配合成熟 |
| React | 函数组件 + Hooks | 生态大，状态方案多 |
| Vite | 官方 Tauri 模板默认 | HMR 快，配置简单 |
| pnpm | 本机已安装 12.18.0 | 锁文件严格，适合桌面工程 |
| Tailwind CSS 4 | CSS-first 配置 | 不再依赖 `tailwind.config.js` |
| Element Plus | Vue 3 组件库 | 管理类桌面应用常用 |

## 工程结构

```text
src/
├── api/              # invoke 封装、事件订阅、DTO 类型
├── components/       # 通用组件
├── composables/      # Vue 组合式函数（React 用 hooks/）
├── layouts/          # 外壳布局、标题栏
├── router/
├── stores/           # Pinia / Zustand
├── views/            # 页面
├── styles/           # 全局样式、Tailwind 入口
├── App.vue / App.tsx
└── main.ts / main.tsx
```

API 层单独抽出的价值：组件不直接拼命令名与参数，类型与错误处理集中在一处。

```ts
// src/api/client.ts
import { invoke } from "@tauri-apps/api/core";

export async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(cmd, args);
  } catch (error) {
    throw new Error(typeof error === "string" ? error : JSON.stringify(error));
  }
}
```

```ts
// src/api/notes.ts
import { call } from "./client";

export interface NoteDto {
  id: string;
  title: string;
  updatedAt: number;
}

export const listNotes = () => call<NoteDto[]>("list_notes");
export const createNote = (input: { title: string; content: string }) =>
  call<NoteDto>("create_note", { input });
```

## Vite 配置

```ts
// vite.config.ts
import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";

export default defineConfig(async () => ({
  plugins: [vue()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**"] },
  },
  envPrefix: ["VITE_", "TAURI_ENV_*"],
  build: {
    target: process.env.TAURI_ENV_PLATFORM === "windows" ? "chrome105" : "safari13",
    minify: process.env.TAURI_ENV_DEBUG ? false : "esbuild",
    sourcemap: !!process.env.TAURI_ENV_DEBUG,
  },
}));
```

要点：

- `server.port` 必须与 `tauri.conf.json` 的 `devUrl` 一致；`strictPort` 让冲突显式失败。
- 忽略 `src-tauri`，避免 Rust 编译产物触发前端重启。
- `envPrefix` 中加入 `TAURI_ENV_*`，才能在前端读取 Tauri 注入的环境变量。
- `build.target` 按平台设置，兼容各平台 WebView 版本。

## 环境变量

- 只有 `VITE_` 前缀（以及显式加入的 `TAURI_ENV_*`）会暴露给前端。
- 不要把密钥放进 `VITE_*`，它们会被打进产物。
- 需要区分开发/生产时，用 `import.meta.env.PROD` 或 Tauri 注入变量，不要硬编码端口。

## 状态管理

| 场景 | Vue | React |
|---|---|---|
| 组件内状态 | `ref` / `reactive` | `useState` / `useReducer` |
| 跨组件共享 | Pinia | Zustand / Context |
| 后端数据缓存 | Pinia + API 层 | Zustand / TanStack Query |
| 多窗口同步 | Rust 端持有事实 + 事件广播 | 同左 |

原则：前端状态是"镜像"，Rust 端是事实来源。窗口重建后应能通过命令重新拉取完整状态。

## 路由

- 桌面应用推荐 `createWebHashHistory`（Vue Router）或 `HashRouter`（React Router），减少自定义协议下的路径问题。
- 需要 history 路由时，确认 `frontendDist` 部署路径与 Vite `base` 配置。
- 多窗口可以通过 URL 参数或 query 指定初始页面，例如 `index.html#/settings`。

## 样式与桌面布局

- Tailwind CSS 4 负责布局与工具类；Element Plus 负责复杂组件。
- 暗色主题统一由 `html.dark` 控制，Tailwind 与 Element Plus 共用。
- 自定义标题栏使用 `data-tauri-drag-region`，高度通常 32–40px。
- 桌面布局建议：左侧导航 + 顶部标题栏 + 内容区；内容区独立滚动，避免整页滚动。
- 不要使用移动端优先的交互（长按、手势）作为唯一入口。

## 错误处理与加载状态

```ts
const loading = ref(false);
const error = ref<string | null>(null);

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
```

桌面应用常见状态：空数据、加载中、失败可重试、离线。不要只处理成功路径。

## 调试

- 开发构建可打开 WebView 开发者工具（右键检查或快捷键）。
- Vue DevTools / React DevTools 在 WebView 中可用性取决于浏览器扩展支持；优先使用 `console` 与网络面板。
- IPC 调试：在 API 层统一打日志，记录命令名、参数摘要、耗时。
- 生产问题：通过 Rust 日志与 `tauri-plugin-log` 收集，不要依赖用户手动开控制台。

## References

- Vue 3 集成、Pinia、路由、组合式函数：`references/vue.md`
- React 集成、Hooks、Zustand、路由：`references/react.md`
- Tailwind CSS 4、Element Plus、暗色主题、桌面布局：`references/ui-styling.md`
- 前端库选型：`../../docs/frontend-libraries.md`
- IPC：`../tauri-ipc/SKILL.md`
