# Electron → Tauri 2 迁移报告

## 一、项目概况

| 项 | 原项目 | 新项目 |
|---|---|---|
| 路径 | `F:\WebstormProjects\node-proj\electron-apps\electron-drizzle-sqlite-demo` | `F:\rust-proj\tauri-app\inknote` |
| 应用名 | InkNote 1.0.0 | InkNote 1.0.0 |
| 桌面框架 | Electron 45 + electron-vite 6 | Tauri 2.12.7 |
| 前端 | Vue 3 + TS + Vite 8 + Tailwind 4 + Element Plus + Pinia + CodeMirror 6 | 完整保留 |
| 数据库 | better-sqlite3 13 + Drizzle ORM 0.45（FTS5） | rusqlite 0.32 bundled-full（FTS5） |
| IPC | `ipcMain.handle` + preload contextBridge | Tauri Commands + Events |
| 打包 | electron-builder (NSIS) | Tauri bundle (NSIS) |

## 二、功能迁移清单

### 2.1 已迁移（全部）

| 模块 | 原功能 | 新实现 | 状态 |
|---|---|---|---|
| 工作台 | 内容统计、最近编辑、收藏、今日/未来 7 天任务、快捷创建 | `commands::search::dashboard_get` + `repo::workspace::dashboard` | 已迁移 |
| 知识库 | 多知识库 CRUD | `commands::spaces::*` + `repo::spaces` | 已迁移 |
| 知识库 | 多级文件夹、重命名、移动、删除级联（文档上移） | `commands::folders::*` + `repo::folders` | 已迁移 |
| 知识库 | 文档 CRUD、收藏、置顶、移动、标题搜索 | `commands::docs::*` + `repo::docs` | 已迁移 |
| 知识库 | `[[双链]]` 解析、反链、自动更新链接 | `repo::docs::resolve_links` / `refresh_links` | 已迁移 |
| 知识库 | 历史版本快照（10 分钟间隔 / 保留 20 份 / 恢复） | `repo::docs::save_doc` / `prune_versions` / `restore_version` | 已迁移 |
| 知识库 | 标签 CRUD、文档/任务标签关联 | `commands::tags::*` + `repo::tags` | 已迁移 |
| 知识库 | Markdown 编辑 + 预览（CodeMirror 6） | 复用原组件，无改动 | 已迁移 |
| 任务 | 列表/看板双视图、优先级、截止日期、备注、状态流转 | `commands::tasks::*` + `repo::tasks` | 已迁移 |
| 任务 | 子任务树、父任务完成联动子任务、级联删除 | `repo::tasks::list_tasks` / `update_task` / `delete_task` | 已迁移 |
| 资源 | 图片/附件磁盘存储、粘贴/拖放、系统程序打开 | `commands::resources::*` + `repo::resources` | 已迁移 |
| 资源 | `inkres://res/<id>` 协议预览 | `Builder::register_uri_scheme_protocol` | 已迁移 |
| 全局搜索 | FTS5 + LIKE 兜底、文档/任务/标签分组、搜索历史 | `repo::search::global_search` + `service::history` | 已迁移 |
| 日历 | 月视图任务截止 + 文档时间线、按日详情 | `commands::search::calendar_range` | 已迁移 |
| 备份 | 手动备份、每日自动备份（前端定时器）、恢复（重启）、保留份数清理 | `service::backup` + `commands::backup::*` | 已迁移 |
| 数据 | JSON 全量导出/导入（对话框选文件） | `service::data_io` + `commands::data::*` | 已迁移 |
| 设置 | 主题、最小化到托盘、字号、自动保存间隔、备份策略 | `service::settings` + `commands::settings::*` | 已迁移 |
| 桌面 | 原生菜单 + 快捷键（Ctrl+N/T/K/, 等） | `tauri::menu` + `Builder::on_menu_event` | 已迁移 |
| 桌面 | 系统托盘（左键切换、右键菜单） | `TrayIconBuilder` | 已迁移 |
| 桌面 | 窗口状态记忆（尺寸/位置/最大化） | `service::settings::save_window_bounds` + 启动恢复 | 已迁移 |
| 桌面 | 打开数据目录、应用缩放、退出、版本信息 | `commands::app::*` | 已迁移 |

### 2.2 未迁移功能

无。原项目全部业务功能已迁移。

说明：Electron 特有的 `contextIsolation`、`sandbox`、`app.setAppUserModelId` 属于 Electron 安全机制，Tauri 2 的 ACL/CSP/最小权限模型已覆盖同等安全目标，不需要逐项迁移。

## 三、数据库迁移

### 3.1 表结构

11 张业务表 + 2 张 FTS5 虚表 + 6 个触发器，字段类型、默认值、NULL 语义与原 Drizzle Schema 完全一致：

- spaces / folders / docs / doc_versions / tags / doc_tags
- tasks / task_tags / resources / doc_resources / links
- docs_fts / tasks_fts（external content + insert/delete/update 触发器）
- schema_migrations（新增，记录迁移版本）

### 3.2 数据类型处理

| Drizzle/JS | Rust/SQLite | 处理方式 |
|---|---|---|
| `int` 主键 AUTOINCREMENT | `i64` + SQLite `INTEGER PRIMARY KEY AUTOINCREMENT` | 直接映射 |
| `Date.now()` 时间戳 | `i64` Unix 毫秒 | `db::now_ms()` |
| boolean（0/1） | `bool` DTO / `i64` 存储 | 查询时 `== 1` 转换 |
| `text` / JSON | `String` | JSON 仅用于 settings/history/ExportPayload 文件，DB 中无 JSON 字段 |
| NULL vs undefined | `Option<T>` | 前端可选字段映射为 `Option`，null 保留为 None |
| BLOB | 不用 | 文件存磁盘，DB 只存元数据 |

### 3.3 迁移机制

- 迁移脚本：`src-tauri/src/db/migrations/0001_init.sql`（内嵌编译）
- 启动时 `db::init()` 执行，按版本记录到 `schema_migrations`
- 每条迁移在事务内执行，失败回滚并阻止应用继续
- `IF NOT EXISTS` 幂等写法：原 Drizzle 库（含 `__drizzle_migrations`、全部表和 FTS）可直接打开，迁移为 no-op，随后重建 FTS 索引
- 不覆盖、不删除、不重建原数据库

### 3.4 兼容性验证

集成测试 `old_drizzle_db_is_compatible` 构造了与原项目结构一致的旧库（含真实数据），验证：

- 打开后数据完整（1 知识库 / 1 文档）
- FTS 索引重建后可搜索
- 迁移版本记录正确

## 四、Electron → Tauri 能力映射

| Electron | Tauri 2 | 说明 |
|---|---|---|
| BrowserWindow | `tauri.conf.json` app.windows + WebviewWindow | 1200×800，最小 940×620，居中，延迟显示 |
| ipcMain / ipcRenderer / contextBridge | `#[tauri::command]` + `invoke()` | 统一封装在 `src/api/index.ts` |
| Menu | `tauri::menu` + `on_menu_event` | 文件/编辑/视图/帮助，快捷键保持一致 |
| Tray | `TrayIconBuilder` | 左键切换、右键菜单、最小化到托盘 |
| dialog | `tauri-plugin-dialog` | 资源导入、JSON 导入导出 |
| shell.openPath | `tauri-plugin-shell` | 打开资源文件、数据目录 |
| app.getPath | `app.path().app_data_dir()` | `%APPDATA%\com.yzqdev.inknote` |
| inkres:// 自定义协议 | `register_uri_scheme_protocol` | 从数据库查 rel_path，读取附件字节返回 |
| nativeTheme | CSS `.dark` 类 + `prefers-color-scheme` | 前端主题系统原样保留 |
| webContents.setZoomFactor | `WebviewWindow::set_zoom` | 菜单缩放 + 设置命令 |
| better-sqlite3 + Drizzle | rusqlite bundled-full | 同步 API 语义直接对应，SQL 集中在 repo 层 |
| window.api (InvokeResult<T>) | `Result<T, AppError>` | 错误直接 reject，前端统一 `unwrap()` |

## 五、Rust 核心模块

| 模块 | 职责 |
|---|---|
| `lib.rs` | Tauri Builder、窗口生命周期、菜单/托盘、inkres 协议、72 个命令注册 |
| `state.rs` | `AppPaths`（数据目录布局）、`AppState`（db / paths / settings / zoom） |
| `error.rs` | `AppError`（Db / Io / Serde / Invalid / NotFound），统一序列化 |
| `models.rs` | 与前端共享的 DTO（camelCase） |
| `db/mod.rs` | 连接、WAL pragma、初始化、FTS 重建、目录大小计算 |
| `db/migrations.rs` | 版本化迁移执行器（事务 + 版本记录） |
| `repo/*` | 10 个 Repository 模块，SQL 集中在此，不使用 ORM |
| `service/*` | settings（原子写 JSON）、history、backup、data_io |
| `commands/*` | 参数校验（`s`/`n`/`on`）+ 委托 repo/service，不写 SQL |

关键方法：

- `repo::docs::resolve_links` / `refresh_links`：`[[双链]]` 解析与链接增量同步
- `repo::docs::save_doc`：快照 + 更新 + 链接刷新
- `repo::tasks::update_task`：状态流转 + 子任务完成联动
- `repo::search::global_search`：FTS5 MATCH + LIKE 兜底合并去重
- `service::backup::create_backup`：db + wal + shm + attachments 一致性快照

## 六、主要依赖与选择原因

| 依赖 | 版本 | 原因 |
|---|---|---|
| `tauri` | 2.12.7 | Tauri 2 核心，本机工作区其他项目同版本 |
| `tauri-plugin-dialog` | 2.8.4 | 文件选择对话框，官方插件 |
| `tauri-plugin-shell` | 2.6.0 | `open` 系统调用（打开附件/目录） |
| `rusqlite` | 0.32 `bundled-full` | 原生同步 SQLite，自带 FTS5，语义对应 better-sqlite3 |
| `chrono` | 0.4 | 本地日期边界、备份时间戳 |
| `serde` / `serde_json` | 1 | DTO 与设置/导入导出 JSON |
| `thiserror` | 2 | 统一错误类型 |
| `uuid` | 1 v4 | 资源文件名去重 |
| `rustc_version` / `wry` | 0.4 / 0.57 | 版本信息（替换 Electron/Node/Chrome 版本显示） |

未引入：`sqlx`（无异步需求）、`tauri-plugin-sql`（SQL 不暴露前端）、`tauri-plugin-fs`（文件操作全在 Rust 后端）、`notification`（原项目未使用）。

## 七、文件变更清单

### 新增

- `F:\rust-proj\tauri-app\inknote\` 整个项目目录，包括：
  - `package.json` / `pnpm-workspace.yaml` / `tsconfig*.json` / `vite.config.ts` / `index.html`
  - `src-tauri/Cargo.toml` / `build.rs` / `tauri.conf.json` / `capabilities/default.json` / `icons/*`
  - `src-tauri/src/**`（32 个 Rust 源文件）
  - `src-tauri/src/db/migrations/0001_init.sql`
  - `src-tauri/tests/db.rs`（11 项集成测试）
  - `src/**`（前端 24 个文件，其中 UI 组件/视图/状态/工具复用原项目）
  - `README.md` / `MIGRATION_REPORT.md` / `.gitignore`

### 修改（相对原项目复用文件的适配）

- `src/shared/types.ts`：`VersionsInfo` 字段从 Electron/Chrome/Node 改为 Tauri/WebView/Rust
- `src/api/index.ts`：从 Electron IPC 封装改为 Tauri invoke 封装（完全重写）
- `src/App.vue` / `src/views/SettingsView.vue`：关于对话框的运行时版本显示
- `src/**/*.vue` / `src/stores/*.ts`：类型导入路径 `../../../shared/types` → `../shared/types`

### 删除

无（原项目只读，未修改）。

## 八、验证记录

| 验证项 | 命令 | 结果 |
|---|---|---|
| 前端类型检查 | `pnpm typecheck` / `npx vue-tsc --noEmit` | 通过 |
| 前端构建 | `pnpm build` | 通过（Vite 8 + esbuild，1 个 chunk 大小警告） |
| Rust 编译检查 | `cargo check` | 通过 |
| Clippy | `cargo clippy` | 通过（9 条风格警告，无错误） |
| Rust 测试 | `cargo test` | 通过：11 passed / 0 failed |
| Tauri 打包 | `pnpm tauri build` | 通过：MSI 5.47 MiB + NSIS 3.90 MiB |

### SQLite 集成测试覆盖（11 项）

1. 迁移建表 + 幂等性
2. 知识库 CRUD
3. 文件夹级联 + 文档上移
4. 文档双链 + 版本快照
5. 任务树 + 状态联动 + 级联删除
6. 标签 CRUD + 文档/任务关联
7. 全局搜索 FTS5 + LIKE 兜底
8. 资源元数据 + 文件读写
9. 工作台 + 日历聚合
10. 旧 Drizzle 库兼容性
11. 关闭重开数据持久化

### 桌面 UI 实测（2026-12-01，Computer Use）

- 窗口与原生菜单（文件/编辑/视图/帮助）显示正常；侧栏导航（工作台/知识库/任务/资源/日历/设置）切换正常
- 版本信息正确显示 `Tauri 2.12.7 · WebView 158.0.4370.45 · Rust 1.100.0`
- 文档创建后 SQLite `docs` 表真实写入（标题 + 正文），关闭重启后数据持久化
- 设置页立即备份生成 `backups/backup-20261201-204601/`（data.db + wal + shm），`settings.json` 持久化窗口状态，完整性检查 `ok`
- Ctrl+K 全局搜索（FTS5）命中新建文档
- 实测发现并修复：Tauri 2 丢弃 `undefined` 参数导致 `docs_create` 报缺失 `title`（前端 `unwrap()` 过滤 undefined + Rust `Option<Value>` 兜底，重建后通过）

### 待验证（需人工／环境）

- 安装包在干净 Windows 环境的安装与运行
- 原项目真实 `sqlite.db` 的二进制级导入验证（集成测试使用结构等价的模拟旧库）

## 九、尚未完成事项

1. 安装包在干净 Windows 环境的安装验证（构建产物已生成，未执行安装）
2. 原项目真实数据库文件的端到端导入验证（结构兼容已通过集成测试确认）

## 十、安全

- Capability：`core:default` + `dialog:default` + `shell:allow-open`
- 未开放任意文件系统 / shell 执行权限
- 所有文件操作在 Rust 后端完成，前端只传业务参数
- 资源路径做穿越校验（`absolute_path`）
- CSP 限制 `default-src 'self'`，仅放行 `ipc:` / `asset:` / `inkres:`
