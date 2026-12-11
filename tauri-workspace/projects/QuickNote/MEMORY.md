# QuickNote 项目长期知识

> 项目：WPF QuickNote → Tauri 2 迁移，路径 `F:\rust-proj\tauri-app\QuickNote`。

## 用户决策（2026-12-11）

- 迁移范围：功能完整优先（非分阶段）。
- 前端栈：Vue 3 + TypeScript。
- 数据兼容：**全新数据结构**，不读取旧 WPF `%APPDATA%\QuickNote\quicknote.db` 数据（用户明确选择）。

## 技术约定

- 应用标识：`com.yzqdev.quicknote`；数据目录沿用 `%APPDATA%\QuickNote\`，表结构全新（pages/recycle/settings）。
- 全局热键注册使用 `RegisterHotKey(NULL, id, MOD_NOREPEAT|..., VK)` + 独立线程 `GetMessageW`，冲突时自动回退 `Alt+Shift+Z`；通过 Tauri event `hotkey-activated` 通知前端切换窗口。
- 剪贴板收集在 Rust 侧 700ms 轮询；便捷复制（鼠标选中即复制）在前端 `mouseup` 事件实现。
- 窗口透明度由前端 CSS `opacity` 实现（Tauri 2 无跨平台窗口透明度 API）。
- 页签 Pinned 只是标题 `★` 标记，不参与排序、不等于窗口置顶（与 WPF 原版一致）。
- 表达式求值器为自研递归下降（src-tauri/src/expr.rs），文本处理在 src-tauri/src/textproc.rs。

## 运行时修复（2026-12-11）

- 数据目录为 `%APPDATA%\QuickNote-Tauri\`（与旧 WPF `%APPDATA%\QuickNote\` 隔离）；用户选择全新数据结构。
- SQLite PRAGMA journal_mode 必须用 `conn.query_row` 而非 `execute_batch`（rusqlite 0.32）。
- Release 构建验证通过：MSI 4.63 MiB / NSIS 3.22 MiB；debug app 实际启动正常（窗口标题 QuickNote）。
