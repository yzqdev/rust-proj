# 多项目索引

> 最后更新：2026-11-29
> 记忆根规则：能唯一匹配本表项目时，记忆文件位于 `projects/<项目标识>/`；否则使用 `.agents/memory/`。
> 初始化工具：`.agents/commands/setup-projects.md`（gen-skill v1.1.7 结构）。

## 路由表

| 项目标识 | 绝对路径 | 状态 | 最近更新 | 记忆目录 |
|---|---|---|---|---|
| gacha-tool | `F:\rust-proj\tauri-app\gacha-tool` | 进行中 | 2026-11-28 | `projects/gacha-tool/` |
| bluecat-koko | `F:\rust-proj\tauri-app\bluecat-koko` | 进行中 | 2026-11-27 | `projects/bluecat-koko/` |
| TermLauncher | `F:\rust-proj\tauri-app\TermLauncher` | 待登记 | — | `projects/TermLauncher/` |
| nbt-studio | `F:\rust-proj\tauri-app\nbt-studio` | 进行中（UI 布局重构，代码中间态——读其 current-task.md 恢复） | 2026-11-29 | `projects/nbt-studio/` |
| inknote | `F:\rust-proj\tauri-app\inknote` | 进行中（Electron → Tauri 2 迁移） | 2026-12-01 | `projects/inknote/` |
| NetScope | `F:\rust-proj\tauri-app\NetScope` | 已完成初始实现（Tauri 2 网络扫描工具） | 2026-12-10 | 项目内 `README.md` / `MEMORY.md` / `known-issues.md` |
| QuickNote | `F:\rust-proj\tauri-app\QuickNote` | 已完成初始实现（WPF → Tauri 2 迁移，构建/启动验证通过） | 2026-12-11 | `projects/QuickNote/` |
| starward-tauri | `F:\rust-proj\tauri-app\starward-tauri` | 进行中（Starward → Tauri 2 完整迁移） | 2026-12-13 | `projects/starward-tauri/` |

## 路径匹配规则

1. 用户给出绝对路径时，按最长前缀匹配本表。
2. 匹配唯一 → 直接使用该项目记忆目录。
3. 匹配不到或多个命中 → 先询问用户，不猜测。
4. 同一路径新增项目时先查重，避免重复登记。

## 新项目接入

1. 验证绝对路径存在（`Test-Path` / `ls`）。
2. 在路由表新增一行。
3. 创建 `projects/<标识>/{current-task.md,MEMORY.md,known-issues.md}`。
4. 不通读、不改写其他项目文件。

## 写入与恢复

- `current-task.md`：交接时覆盖更新（格式见 `.agents/commands/session-handoff.md`）。
- `MEMORY.md`：对话中产生长期知识时查重更新（不限于交接）。
- `known-issues.md`：确认原因或解决方式后追加/修订（不限于交接）。
- `worklog.md`：始终写工作区根目录 `.agents/memory/worklog.md`，不按项目拆分。

## 恢复用法（新对话）

给出项目绝对路径 → AI 查本表匹配项目 → 读 `projects/<标识>/current-task.md`（以及根与项目的 `known-issues.md` / `MEMORY.md`）→ 核对实际路径与 git status → 从「下一步计划」继续。
