# 当前任务状态

> 最后更新：2026-11-29 14:28
> 状态：进行中（代码处于中间态，**当前不可编译**，见「当前问题」）
> 记忆根：`projects/nbt-studio/`
> 项目根目录：`F:\rust-proj\tauri-app\nbt-studio`
> 当前目标：UI 布局对齐原版 NBT Studio——树占满主区域、紧凑密度、右键菜单为主交互（响应用户"界面差别太大/高度不一致"批评的第二轮重构）

## 1. 已完成

此前阶段（均已验证）：fnbt 移植（49 测试）、应用层、五轮功能、GUI 实测修复 4 bug、第一轮 UI 对齐（label 格式/字母图标/根名=文件名/菜单栏）。

**本轮进行中的第二层布局重构**（响应用户贴原版截图批评布局密度差异）：

- `src/App.vue` **已全量重写**（新结构）：
  - 移除右侧详情面板——树占满主区域，操作改为右键上下文菜单（原版交互方式）
  - 紧凑图标工具栏（el-button size=small :icon，无文字）、菜单栏紧凑、树常驻（无 emoji 空态）
  - 新增：CtxItem/ctx ref、onNodeContextmenu（含多选批量项、region 项、标量/容器分类项）、runCtx
  - regionRemove/regionMove/onUndo/onRedo 等改用 editDocId/selected.doc_id 路由
  - 菜单 File 子菜单内嵌最近文件列表（'recent:'+path 前缀索引，onMenuSelect 解析）
- 交互设计已定稿：右键菜单项按节点类型动态构建；状态栏仅显示 doc 数+路径；主题/语言切换移入工具栏右侧

## 2. 修改过的文件

### 修改

- `src/App.vue` —— 全量重写：树占满布局、右键菜单逻辑、图标工具栏、菜单内嵌最近文件（**未验证编译**）
- 前几轮已改：`src-tauri/src/model.rs`（list_element_type/根名=文件名）、`src-tauri/src/commands.rs`（folder 根名覆盖、e2e 断言）、`src/theme/icons.ts`（字母图标）、`src/components/NbtTree.vue`（labelRest/plural/路由三分/el-tree 迁移/docId watch）、`src/api.ts`（NodeDto.list_element_type）、`src/i18n/*.ts`

### 删除

- 无（本轮无删除；App.vue 重写属于修改）

## 3. 当前问题

**代码处于中间态，`pnpm run build` 当前会失败**，缺口清单：

1. `src/components/NbtTree.vue` 缺 `node-contextmenu` emit——App.vue 绑定了 `@node-contextmenu="onNodeContextmenu"`，需要：`const emit = defineEmits` 中加 `(e: "node-contextmenu", event: MouseEvent, dto: NodeDto): void`，模板 el-tree 上加 `@node-contextmenu="(event, data) => emit('node-contextmenu', event, data.dto)"`
2. `src/components/NbtTree.vue` 需支持 docId=0：App.vue 树常驻（不再 v-if），无文档时 `:doc-id="0"`——loadChildren level 0 需在最前加 `if (props.docId === 0) { resolve([]); return; }`（否则报错弹窗）
3. `src/style.css` **重写被中断未写入**（旧版仍是类型徽章/大行高样式，无 ctx-menu/密度/+− 展开）。完整新版内容已在本会话写好（Write 被拒），要点：body 12px；.menubar 34px 无下箭头；.toolbar 紧凑图标；tree 行高 20px、字体 12px、图标 12px；**+/− 展开框 CSS**（隐藏 expand-icon svg，::after content "+" / is-expanded 时 "−"，--leaf 无框）；虚线参考线 left:8px；.ctx-menu/.ctx-item/.ctx-danger/.ctx-divider 样式；移除 .node-type/.detail-pane 相关
4. `src/i18n/zh.ts`/`en.ts` 缺 `recent.title` key（菜单内嵌最近文件标题）——补 zh:"最近文件" / en:"Recent"
5. App.vue 有未使用变量 `namedSelection`（vue-tsc 可能报错）——删除即可

## 4. 下一步计划

1. 按上表 1-5 补齐 NbtTree emit/docId=0、style.css 重写、i18n key，删 namedSelection
2. `pnpm run build` 修到通过，`pnpm tauri build --no-bundle` 重建
3. GUI 截图对比原版验证：树占满、行高 ~20px、+/- 展开框、右键菜单可用、无右侧面板
4. 回归：cargo test --lib 12/12、fnbt 49/49
5. 补写 known-issues（本轮布局重构的坑）与 worklog（本轮摘要，接续已有 UI 对齐条目）

## 5. 重要技术决策

- 决策：**移除右侧详情面板，树占满主区域，操作走右键菜单**
- 原因：原版 NBT Studio 就是满屏树+右键菜单+双击编辑；右侧面板是复刻版自创布局，是"界面差别太大"批评的主因
- 影响范围：App.vue 布局与交互入口、NbtTree 事件、状态栏职责（路径显示并入状态栏）

- 决策：树节点展开钮用 CSS 伪造 +/- 方框（隐藏 el-tree caret svg、::after 内容切换、--leaf 类去框）
- 原因：el-tree 无展开图标 slot；纯 CSS 可达成 WinForms 观感且不改交互逻辑
- 影响范围：仅 style.css

## 6. 恢复工作说明

1. 先读根 `.agents/memory/` 与 `projects/nbt-studio/` 的 current-task / MEMORY / known-issues
2. `git diff`（无 git）→ 直接检查：App.vue 是否含 onNodeContextmenu、NbtTree 是否含 node-contextmenu emit、style.css 是否含 .ctx-menu（三处都在才算中间态完整）
3. 按「当前问题」清单 1-5 补齐后构建
4. 以 `F:\rust-proj\tauri-workspace\.ai-workspace\temp\nbtstudio_ui_test\新的世界`（存档副本）做 GUI 对比验证；真实存档勿动
