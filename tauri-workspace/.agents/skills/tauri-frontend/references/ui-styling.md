# Tailwind CSS 4、Element Plus 与桌面布局

## 一、Tailwind CSS 4 接入（Vite）

```powershell
pnpm add tailwindcss @tailwindcss/vite
```

```ts
// vite.config.ts
import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";
import tailwindcss from "@tailwindcss/vite";

export default defineConfig({
  plugins: [vue(), tailwindcss()],
});
```

```css
/* src/styles/main.css */
@import "tailwindcss";

@theme {
  --font-sans: "Inter", "Microsoft YaHei", system-ui, sans-serif;
  --color-brand-50: oklch(0.97 0.02 250);
  --color-brand-500: oklch(0.62 0.16 250);
  --color-brand-900: oklch(0.32 0.08 250);
  --radius-window: 0.5rem;
}
```

v4 的要点：

- 不再需要 `tailwind.config.js`；主题用 `@theme` 中的 CSS 变量定义。
- 默认自动扫描项目源码；需要额外目录时用 `@source "../some-dir";`。
- 确实需要旧版 JS 配置时用 `@config "../tailwind.config.js";`，但新项目不建议。
- `@import "tailwindcss";` 必须放在 CSS 入口顶部（在其它 `@import` 之后、规则之前）。

## 二、暗色主题

Element Plus 用 `html.dark` 切换暗色。让 Tailwind 的 `dark:` 也跟随这个类：

```css
@import "tailwindcss";
@custom-variant dark (&:where(.dark, .dark *));
```

切换：

```ts
export function setTheme(theme: "light" | "dark") {
  document.documentElement.classList.toggle("dark", theme === "dark");
  localStorage.setItem("theme", theme);
}
```

初始化时读取系统偏好或上次选择：

```ts
const stored = localStorage.getItem("theme");
const prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
setTheme(stored === "dark" || (stored === null && prefersDark) ? "dark" : "light");
```

## 三、Element Plus 接入

```powershell
pnpm add element-plus @element-plus/icons-vue
```

完整引入：

```ts
// src/main.ts
import { createApp } from "vue";
import ElementPlus from "element-plus";
import zhCn from "element-plus/es/locale/lang/zh-cn";
import "element-plus/dist/index.css";
import "element-plus/theme-chalk/dark/css-vars.css";
import "./styles/main.css";
import App from "./App.vue";

createApp(App).use(ElementPlus, { locale: zhCn }).mount("#app");
```

按需引入（推荐正式项目）：

```powershell
pnpm add -D unplugin-auto-import unplugin-vue-components
```

```ts
// vite.config.ts
import AutoImport from "unplugin-auto-import/vite";
import Components from "unplugin-vue-components/vite";
import { ElementPlusResolver } from "unplugin-vue-components/resolvers";

export default defineConfig({
  plugins: [
    vue(),
    tailwindcss(),
    AutoImport({ resolvers: [ElementPlusResolver()] }),
    Components({ resolvers: [ElementPlusResolver()] }),
  ],
});
```

按需引入后不再需要全量 `element-plus/dist/index.css`，但暗色变量仍需引入 `element-plus/theme-chalk/dark/css-vars.css`。

Tailwind 与 Element Plus 共存：

- Tailwind 的 preflight 会重置部分基础样式，可能与 Element Plus 默认样式有细微差异；如遇按钮/输入框样式异常，检查引入顺序，必要时关闭 preflight 的相关部分。
- 不要在同一个组件里用 Tailwind 重写 Element Plus 的内部结构 class；用组件自带的 `class` / CSS 变量定制。
- Element Plus 的 CSS 变量（`--el-color-primary` 等）可以在 `@theme` 或全局样式中覆盖，使两套体系颜色一致。

## 四、桌面外壳布局

```vue
<template>
  <div class="flex h-screen flex-col overflow-hidden bg-white text-slate-900 dark:bg-slate-900 dark:text-slate-100">
    <header class="flex h-9 shrink-0 items-center justify-between border-b px-3" data-tauri-drag-region>
      <span class="text-sm font-medium">My App</span>
      <div class="flex gap-1" @mousedown.stop>
        <button class="h-7 w-9 hover:bg-slate-200 dark:hover:bg-slate-700" @click="minimize">—</button>
        <button class="h-7 w-9 hover:bg-slate-200 dark:hover:bg-slate-700" @click="toggleMax">□</button>
        <button class="h-7 w-9 hover:bg-red-500 hover:text-white" @click="close">×</button>
      </div>
    </header>

    <div class="flex min-h-0 flex-1">
      <aside class="w-52 shrink-0 overflow-y-auto border-r p-2">
        <nav class="space-y-1">
          <RouterLink to="/" class="block rounded px-3 py-2 hover:bg-slate-100 dark:hover:bg-slate-800">首页</RouterLink>
          <RouterLink to="/settings" class="block rounded px-3 py-2 hover:bg-slate-100 dark:hover:bg-slate-800">设置</RouterLink>
        </nav>
      </aside>

      <main class="min-w-0 flex-1 overflow-auto p-4">
        <RouterView />
      </main>
    </div>
  </div>
</template>
```

布局原则：

- 外层 `h-screen overflow-hidden`，内容区独立滚动，避免整页滚动。
- 侧边栏固定宽度，内容区 `min-w-0` 防止 flex 子项撑破。
- 标题栏高度固定（32–40px），按钮尺寸与系统窗口按钮接近。
- 暗色模式用同一套语义色（`bg-white dark:bg-slate-900`）。

## 五、响应式与窗口缩放

- 桌面窗口可能被拖到很窄；侧边栏在窄宽度下可折叠。
- 使用容器查询或 `@media (max-width: ...)` 调整布局。
- 表格优先横向滚动，不要压缩到不可读。
- 弹窗使用 Element Plus 的 `width` 百分比或 `max-width`，避免超出小窗口。

## 六、动画与性能

- 桌面动画保持克制，避免大面积 blur、阴影与持续动画。
- 列表项过渡使用 `transition-colors`、`transition-transform` 等低成本属性。
- 大列表用虚拟滚动，不要用 CSS 动画渲染上千节点。
- Element Plus 的 `el-table` 大数据量时开启虚拟滚动或分页。

## 七、资源与字体

- 字体随包分发，不要依赖 Google Fonts 等外部 CDN（离线与 CSP 都会受影响）。
- 图片放在 `src/assets` 或 `public`，由 Vite 处理；需要运行时读取的用户文件走 Tauri asset 协议。
- 图标用 `@element-plus/icons-vue` 或 Lucide，按需引入。

## 八、检查清单

1. `main.css` 中 `@import "tailwindcss";` 是否在顶部？
2. `html.dark` 切换时，Element Plus 暗色变量是否已引入？
3. `vite.config.ts` 是否同时注册了框架插件与 `tailwindcss()`？
4. 是否把密钥写进了 `VITE_*` 变量？
5. 打包后字体、图片、图标是否都在本地？
6. 外层布局是否避免整页滚动？
