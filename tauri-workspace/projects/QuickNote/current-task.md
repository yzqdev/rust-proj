# QuickNote 当前任务

## 状态（2026-12-11 — 已完成初始迁移）

WPF → Tauri 2 迁移初始实现完成，构建与启动验证通过。

## 已完成

- 项目骨架：Vue 3 + TS + Vite 8 + Tauri 2.13，路径 `F:\rust-proj\tauri-app\QuickNote`
- Rust 后端：SQLite（pages/recycle/settings）、表达式求值、文本处理、搜索/提醒、Windows 全局热键/自启动/角触发、托盘
- 前端 UI：多页签、编辑器（行号/换行/缩进/列表续行/计算/提醒）、查找替换、全局搜索、回收站、设置、文本处理、提醒列表、字体/快捷键/关于对话框
- 验证：`pnpm build` 通过；`cargo check` 通过（有少量未清理警告）

## 下一步（可选增强）

1. 桌面 UI 逐项手动交互验证（托盘、热键、设置持久化、回收站）——构建与启动已验证，交互未逐项截图
2. 安装包在干净 Windows 环境的安装验证
3. 如需迁移旧 WPF 数据，需单独编写数据转换脚本（当前按用户选择未迁移）

## 关键上下文

- 用户选择「全新数据结构」，不迁移旧 WPF 数据
- 热键默认 Alt+Z，冲突回退 Alt+Shift+Z
- 数据目录 `%APPDATA%\QuickNote-Tauri\`（与旧版完全隔离）
- Release 产物：`F:\deps\cargo-target\release\bundle\{msi\QuickNote_1.0.0_x64_en-US.msi,nsis\QuickNote_1.0.0_x64-setup.exe}`

## 2026-12-11 Computer Use 桌面 UI 验证（已完成）

验证方式：Vite dev server + debug 二进制，通过 CUA 观察与交互。

- 主界面：菜单栏（文件/编辑/格式/工具/帮助）、页签、行号栏、编辑器、状态栏正常渲染
- 编辑器输入 "Hello QuickNote 测试" → 状态栏 "18 字符"，1.2s 后 SQLite pages 表真实写入
- 文件菜单（新建页面/从文件载入/导出当前页/全部导出/回收站/退出）正常；点击新建页面后出现第二个页签
- Ctrl+Enter 计算：`1+2*3` → `7`（状态栏与编辑器均正确）
- Ctrl+E 插入提醒：文本末尾追加 `@提醒 2026-12-11 22:19 提醒事项`
- Ctrl+Shift+F 全局搜索：搜索 "Hello" 命中"新页面 第1行"并显示片段
- 工具菜单完整；设置面板：勾选"自动换行"并保存后，SQLite settings 表 `wordWrap: true`（持久化通过）
- 文本处理：Base64 编码结果正确；查找替换：搜索"测试"状态栏显示"找到：第 1 行"
- 验证后已清理测试进程与 `%APPDATA%\QuickNote-Tauri` 测试数据，保留用户原 WPF 进程

验证中发现并修复：热键停止消息用 `WM_QUIT(0x0012)` 导致应用启动即退出（已改 `WM_APP+2`）；此修复包含在最终 release 构建中。
