# 前端库选型（Tauri 桌面应用）

本文件说明常见前端库在 Tauri 桌面应用中的适用性。Tauri 前端本质是运行在 WebView 中的 Web 应用，绝大多数浏览器库可用，但桌面场景对包体积、离线能力、原生交互有额外要求。

## 一、框架与构建

| 类别 | 选择 | 适用性 | 说明 |
|---|---|---|---|
| 框架 | Vue 3 | 推荐 | Composition API + `<script setup>`，与 Element Plus 配合成熟 |
| 框架 | React | 推荐 | 函数组件 + Hooks；生态大，状态方案选择多 |
| 构建 | Vite | 推荐 | Tauri 官方模板默认；HMR 快，配置简单 |
| 包管理 | pnpm | 推荐 | 本机已安装；磁盘占用小，锁文件严格 |
| 语言 | TypeScript | 推荐 | IPC 类型、配置、组件 Props 都能受益 |

## 二、UI 与样式

| 类别 | 库 | 适用性 | 说明 |
|---|---|---|---|
| CSS 框架 | Tailwind CSS 4 | 推荐 | v4 使用 CSS-first 配置（`@import "tailwindcss"`、`@theme`），不再依赖 `tailwind.config.js` |
| Vue 组件库 | Element Plus | 推荐 | 表格、表单、弹窗适合管理类桌面应用；注意按需引入与暗色主题 |
| Vue 组件库 | Naive UI / Arco Design | 可选 | 主题定制能力强；团队熟悉度优先 |
| React 组件库 | Ant Design / shadcn/ui | 可选 | Ant Design 组件全；shadcn/ui 可控性强、体积按需 |
| 图标 | Lucide | 推荐 | 图标统一、tree-shaking 友好 |
| 动画 | Motion | 可选 | 桌面端动画应克制，避免影响低配设备 |
| CSS 预处理 | SCSS | 可选 | Tailwind 已覆盖大部分场景；需要复杂嵌套时再用 |

Tailwind CSS 4 与 Element Plus 共存时，注意：

- Tailwind 的 preflight 会重置基础样式，可能与 Element Plus 的默认样式有细微冲突，必要时调整引入顺序或关闭部分 preflight。
- Element Plus 暗色主题通过 `html.dark` 类切换；Tailwind 4 可用 `@custom-variant dark (&:where(.dark, .dark *));` 让 `dark:` 变体跟随同一开关。

## 三、状态管理与路由

| 类别 | 库 | 适用性 | 说明 |
|---|---|---|---|
| Vue 状态 | Pinia | 推荐 | 与 Vue 3 配套；适合保存窗口级 UI 状态与后端数据缓存 |
| React 状态 | Zustand | 推荐 | 轻量，避免 Redux 样板代码 |
| Vue 路由 | Vue Router | 推荐 | 桌面应用建议 `createWebHashHistory`，减少自定义协议下的路径问题 |
| React 路由 | React Router | 推荐 | 同样建议 hash 路由或确认 `frontendDist` 部署路径 |
| 服务端状态 | TanStack Query | 可选 | 对接后端 HTTP 时有用；纯 IPC 场景收益有限 |

原则：**Rust 端是业务事实来源**。前端状态库适合缓存展示数据、UI 状态；不要把关键业务状态只存在前端，否则窗口重建或多窗口会不一致。

## 四、请求与数据

| 类别 | 库 | 适用性 | 说明 |
|---|---|---|---|
| HTTP | Axios / ofetch / fetch | 可选 | Tauri 应用优先走 `invoke`；需要直接请求外部 API 时再引入 |
| 表单 | VeeValidate + Zod | 可选 | Vue 表单校验；Zod 也可用于 IPC 返回值运行时校验 |
| 校验 | Zod | 推荐 | 前端边界校验；与 TypeScript 类型配合 |
| 日期 | Day.js / date-fns | 可选 | 优先用原生 `Intl`，复杂时再引入 |
| 图表 | ECharts | 推荐 | 桌面报表、监控面板；注意按需引入减小包体积 |
| Markdown | markdown-it | 可选 | 渲染说明文档、日志 |
| 编辑器 | Monaco Editor / CodeMirror | 可选 | Monaco 体积大但功能全；轻量场景选 CodeMirror |
| 虚拟列表 | TanStack Virtual | 推荐 | 大表格/长列表性能优化 |
| 拖拽 | VueDraggable / dnd-kit | 可选 | 排序、看板；注意与 Tauri 文件拖放（`dragDropEnabled`）区分 |
| 工具函数 | VueUse / Lodash | 可选 | VueUse 提供大量组合式工具；Lodash 按方法引入 |

## 五、桌面场景的特殊考虑

| 关注点 | 建议 |
|---|---|
| 包体积 | 优先按需引入；避免整包引入 UI 库与图表库；用 `pnpm build` 后分析产物 |
| 离线可用 | 不依赖 CDN；字体、图标、静态资源随包分发 |
| 路由 | 使用 hash 路由，或在确认 `frontendDist` 部署方式后使用 history 路由 |
| 窗口缩放 | 使用响应式布局；避免固定像素写死整个界面 |
| 暗色主题 | 统一用 `html.dark` 或 CSS 变量控制，Tailwind 与组件库共用一套变量 |
| 原生交互 | 文件对话框、托盘、通知、快捷键走后端或官方插件，不要用浏览器 Hack |
| 安全 | 不渲染不可信 HTML；Markdown 必须清洗；不要把密钥写进前端包 |
| 多窗口 | 每个窗口是独立 WebView 上下文，状态不共享；需要同步时通过后端事件广播 |

## 六、不推荐的组合

- 为桌面应用引入 SSR 框架（Next.js/Nuxt）并以服务端模式运行：Tauri 打包的是静态前端，SSR 运行时不适用。若使用这些框架，应使用静态导出模式。
- 用浏览器 `localStorage` 存关键业务数据：清缓存或多窗口场景容易丢失/不一致，重要数据放 Rust 端 SQLite 或 store 插件。
- 用 CDN 加载运行时依赖：离线环境会失效，也不利于 CSP 收紧。
- 同时引入多套 UI 组件库：样式冲突、体积膨胀，维护成本高。
