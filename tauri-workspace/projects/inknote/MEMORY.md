# inknote 项目长期知识

## 项目背景

- 路径：`F:\rust-proj\tauri-app\inknote`
- 来源：从 `F:\WebstormProjects\node-proj\electron-apps\electron-drizzle-sqlite-demo`（InkNote，Electron 45 + Drizzle ORM + better-sqlite3）完整迁移
- 目标：Tauri 2 + Rust + rusqlite + Vue 3 的独立桌面应用；原项目只读，不作为运行时依赖
- 迁移报告：`MIGRATION_REPORT.md`；README：`README.md`

## 技术约定

- 数据库：rusqlite `bundled-full`（含 FTS5），原 Drizzle 库结构完全兼容，可直接复制旧 `sqlite.db` 与 `attachments/` 到 `app_data_dir()` 使用
- 迁移：`src-tauri/src/db/migrations/0001_init.sql`，`IF NOT EXISTS` 幂等写法 + `schema_migrations` 版本表，事务执行
- 分层：`db` → `repo` → `service` → `commands`；SQL 只在 repo，命令层只校验参数
- 前端：Vue 3 组件/视图/Pinia store 原样复用，只重写 `src/api/index.ts` 为 Tauri invoke 封装
- 插件仅 dialog + shell；文件/数据库操作全在 Rust 后端，最小权限

## 验证基线（2026-12-01）

- `cargo test`：11/11 通过（含旧库兼容、FTS、双链、版本、任务联动）
- `pnpm build`：通过
- `pnpm tauri build`：通过，产物 MSI + NSIS 在 `F:\deps\cargo-target\release\bundle\`（因共享 CARGO_TARGET_DIR）
