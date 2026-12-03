# inknote 当前任务状态

> 最后更新：2026-12-01

## 当前进展

Electron → Tauri 2 完整迁移已完成全部 8 个阶段。

- 新项目路径：`F:\rust-proj\tauri-app\inknote`
- 原项目：`F:\WebstormProjects\node-proj\electron-apps\electron-drizzle-sqlite-demo`（只读，未改动）
- 迁移报告：`MIGRATION_REPORT.md`
- 功能迁移：9 大模块全部迁移，无未迁移功能
- 验证：前端 typecheck/build、Rust check/clippy/test（11/11）、Tauri release 构建全部通过；2026-12-01 用 Computer Use 完成桌面 UI 实测（菜单/导航/文档写入/备份/搜索/持久化/版本信息均正常）
- 实测发现并修复：Tauri 2 丢弃 `undefined` 参数导致 `docs_create` 报缺失 `title`；前端 `unwrap()` 过滤 undefined + Rust `Option<Value>` 兜底，重建后通过
- 安装包：`F:\deps\cargo-target\release\bundle\msi\InkNote_1.0.0_x64_en-US.msi`（5.47 MiB）、`F:\deps\cargo-target\release\bundle\nsis\InkNote_1.0.0_x64-setup.exe`（3.91 MiB）
- 应用当前仍在运行（PID 51312，测试用，含 1 篇测试文档和 1 个备份）

## 关键上下文

- 数据库位于 `app_data_dir()`（identifier `com.yzqdev.inknote`），原 Electron 版 sqlite.db 与 attachments 目录结构完全兼容，可直接复制迁移
- npm Tauri 包版本必须与 Cargo.lock 中 Rust crate 版本对齐（api 2.12.5 / dialog 2.8.4 / shell 2.6.0 / tauri 2.12.7）
- pnpm 12 构建脚本白名单在 `pnpm-workspace.yaml` 的 `allowBuilds`
- 因共享 `CARGO_TARGET_DIR=F:/deps/cargo-target`，构建产物不在项目目录

## 未完成任务 / 下一步

1. 安装包在干净 Windows 环境的安装验证
2. 如需验证真实旧数据迁移：复制原项目根目录的 `sqlite.db` 与 `attachments/` 到 `%APPDATA%\com.yzqdev.inknote\`，启动应用确认数据可见（注意先备份当前测试数据目录）
3. 测试数据清理：当前数据目录有 1 篇测试文档、1 个备份；如需干净状态可删除 `%APPDATA%\com.yzqdev.inknote\` 下对应内容
4. Clippy 仍有 9 条风格警告（冗余闭包、复杂类型），非阻塞；如需清理可处理
