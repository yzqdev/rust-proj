# InkNote（Tauri 2 版）

个人知识工作空间：知识库文档（Markdown 双链）、任务看板、资源管理、全文搜索、日历、备份。
数据全部保存在本地 SQLite，不上传任何服务器。

技术栈：Tauri 2 + Rust 1.100 stable + rusqlite（bundled-full / FTS5）+ Vue 3 + TypeScript + Vite 8 + Tailwind CSS 4 + Element Plus + Pinia + CodeMirror 6。

本项目由 Electron 版（`F:\WebstormProjects\node-proj\electron-apps\electron-drizzle-sqlite-demo`）完整迁移而来，不依赖 Electron / Node.js 后端运行时。

## 环境要求

依据本机环境快照（`.agents/docs/environment.md`）：

- Rust 1.100.0 stable（x86_64-pc-windows-msvc），Cargo 1.100.0
- Node 26.13.0 / pnpm 12.18.0（项目使用 `pnpm@12.18.0`）
- Visual Studio Professional 2026 含 MSVC C++ 生成工具
- WebView2 Runtime 158.0.4370.45
- Tauri CLI 未全局安装：使用项目内 `pnpm tauri`

## 开发

```powershell
cd F:\rust-proj\tauri-app\inknote
pnpm install
pnpm dev              # Vite 开发服务器（1420 端口）
pnpm tauri dev        # Tauri 开发模式（前端 + Rust）
```

## 验证命令

```powershell
pnpm typecheck                       # vue-tsc 类型检查
pnpm build                           # 前端类型检查 + Vite 构建
cd src-tauri
cargo check                          # Rust 编译检查
cargo clippy                         # Clippy
cargo test                           # SQLite 集成测试（11 项）
cd ..
pnpm tauri build                     # Release 构建 + Windows 安装包
```

## 数据库

路径：Tauri `app_data_dir()`，即 `%APPDATA%\com.yzqdev.inknote\`（identifier 为 `com.yzqdev.inknote`）。

目录结构：

```text
<app_data_dir>/
├── data.db            # SQLite 主库（WAL 模式）
├── data.db-wal
├── data.db-shm
├── attachments/       # 资源/附件文件
├── backups/           # 备份（db + 附件一致性快照）
├── settings.json      # 应用设置
└── search-history.json
```

迁移机制：`src-tauri/src/db/migrations/0001_init.sql`，启动时按版本执行，事务包裹，记录到 `schema_migrations` 表；使用 `IF NOT EXISTS` 幂等写法，可直接打开原 Electron 版数据库而不丢失数据。启动后重建 FTS5 索引。

从原版迁移数据：将原项目根目录的 `sqlite.db` 复制为 `<app_data_dir>\data.db`，将 `attachments/` 复制到 `<app_data_dir>\attachments/`，启动应用即可（旧表结构与 FTS 触发器完全兼容）。

## Windows 打包

```powershell
pnpm tauri build
```

产物位于 `src-tauri/target/release/bundle/`：NSIS 安装包（`.msi` / `.exe`）。图标来自 `src-tauri/icons/`，由 `pnpm tauri icon` 基于原始 `icon.png` 生成。

## 架构

```text
src-tauri/src/
├── lib.rs             # Builder、窗口、菜单、托盘、inkres 协议、命令注册
├── main.rs            # 进程入口
├── state.rs           # AppState（db / paths / settings / zoom）
├── error.rs           # AppError 统一错误
├── models.rs          # DTO（camelCase，与前端 TS 契约一致）
├── db/                # 连接、迁移
├── repo/              # SQL 数据访问（spaces/folders/docs/tasks/tags/resources/search/workspace）
├── service/           # 设置、搜索历史、备份、JSON 导入导出
└── commands/          # 命令层：参数校验 + 委托 service/repo
src/
├── api/index.ts       # 统一 invoke 封装（对应 shared/types.ts）
├── shared/types.ts    # 前后端共享类型契约
├── stores/            # Pinia 状态（与原版一致）
├── views/             # 6 个页面（与原版一致）
├── components/        # 侧栏、全局搜索、Markdown 编辑器、标签选择
└── router/            # Hash 路由（与原版一致）
```

## Electron → Tauri 能力对应

| Electron 原实现 | Tauri 2 实现 |
|---|---|
| `BrowserWindow` | `tauri.conf.json` 的 `app.windows` + `WebviewWindow` API |
| `ipcMain.handle` / `ipcRenderer.invoke` | `#[tauri::command]` + `invoke()`（`@tauri-apps/api/core`） |
| `contextBridge` 暴露 `window.api` | 前端 `src/api/index.ts` 统一封装 |
| `Menu` / `MenuItem` | `tauri::menu` + `Builder::on_menu_event` |
| `Tray` | `tauri::tray::TrayIconBuilder` |
| `dialog.showOpenDialog/SaveDialog` | `tauri-plugin-dialog` |
| `shell.openPath` | `tauri-plugin-shell` 的 `Shell::open` |
| `app.getPath('userData')` | `app.path().app_data_dir()` |
| `inkres://` 协议 | `Builder::register_uri_scheme_protocol` |
| `nativeTheme` | CSS `.dark` 类 + `prefers-color-scheme`（前端） |
| `webContents.setZoomFactor` | `WebviewWindow::set_zoom` |
| better-sqlite3 + Drizzle ORM | rusqlite（bundled-full）+ 手写 SQL Repository |
| `window.api` 类型契约（`InvokeResult<T>`） | 直接 `Result<T, AppError>`，前端 `invoke` reject 抛错 |

## 权限

`src-tauri/capabilities/default.json`：`core:default`、`dialog:default`、`shell:allow-open`。
未开放任意文件系统或 shell 执行权限；数据库、文件读写、备份全部在 Rust 后端完成，前端不接触绝对路径。
