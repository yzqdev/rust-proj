# 架构说明

## 1. 总体架构

```text
┌──────────────────────────── WebView（Vue 3 + TypeScript） ───────────────────────────┐
│  App.vue（外壳：导航 / 主题 / 状态栏 / 迁移提示）                                     │
│  WorkspaceListView      SettingsView        LogsView                                 │
│  WorkspaceEditDialog    LaunchResultDialog                                           │
│  Pinia：app（配置/校验/启动）  logs（实时日志）                                       │
│  api/index.ts：invoke 封装 + 统一错误文本                                            │
└───────────────────────────────▲───────────────────────────────┬──────────────────────┘
                    Tauri IPC（Command / Event）                 │
┌───────────────────────────────┴───────────────────────────────▼──────────────────────┐
│  src-tauri（Tauri 装配层）                                                           │
│  api.rs：14 个 #[tauri::command]（参数接收与转发）                                   │
│  state.rs：AppState = ConfigStore + WorkspaceService + Logger                        │
│  lib.rs：插件、setup、invoke_handler                                                 │
└───────────────────────────────▲──────────────────────────────────────────────────────┘
                                │ 直接函数调用（无 IPC）
┌───────────────────────────────┴──────────────────────────────────────────────────────┐
│  src-tauri/core（term launcher-core，不依赖 Tauri，可独立单测）                      │
│  models / config / validation / init_script / terminal / service / logging / paths   │
└──────────────────────────────────────────────────────────────────────────────────────┘
```

分层原则：**Vue 只做界面与交互状态；所有系统操作（文件、进程、配置、日志）由 Rust 完成**。Tauri 层只负责 IPC 与事件桥接，业务规则全部在 `termlauncher-core`。

## 2. 前后端职责

| 职责 | 前端（Vue） | 后端（Rust） |
|---|---|---|
| 页面渲染、布局、主题 | ✔ | |
| 表单编辑与本地草稿 | ✔ | |
| 调用 Command、展示结果/错误 | ✔ | |
| 配置读写、校验、备份、迁移 | | ✔ |
| 命令渲染（EncodedCommand / cmd） | | ✔ |
| wt.exe / Shell 定位、进程启动与等待 | | ✔ |
| 打开目录、文件选择对话框落点 | 触发 | ✔（启动 explorer / 解析路径） |
| 文件日志、日志环形缓冲 | 展示 | ✔ |
| 系统权限与安全边界 | | ✔（Capabilities + 参数校验） |

## 3. Rust 模块划分

### `term launcher-core`（`src-tauri/core/src`）

| 模块 | 作用 | 关键类型 / 函数 |
|---|---|---|
| `models.rs` | 领域模型与 JSON 格式（camelCase、PascalCase 枚举、null 省略） | `WorkspaceConfig`、`WorkspaceDefinition`、`TerminalCommand`、`TerminalCommandType`、`ValidationReport`、`LaunchResult`、`RuntimeInfo`、`LogEntry` |
| `errors.rs` | 统一错误 `AppError`（ConfigLoad/ConfigSave/Launch/Io/InvalidArgument），实现 `Serialize` 供 IPC 返回 | `AppError` |
| `paths.rs` | 数据目录解析与旧配置路径 | `AppPaths::{resolve, config_file, backup_dir, log_dir, legacy_config_file}` |
| `platform.rs` | Shell 与 wt.exe 定位（配置 → WindowsApps → PATH） | `ShellLocator` trait、`SystemShellLocator`、`locate_windows_terminal` |
| `validation.rs` | 工作区 / 配置校验，错误码与 WPF 一致 | `WorkspaceValidator::{validate, validate_config}` |
| `init_script.rs` | pwsh / cmd 初始化命令构造 | `build_shell_arguments`、`powershell::{build, build_init_script, encode_init_script}`、`cmd::{build, quote}` |
| `terminal/args.rs` | wt 参数数组构造 | `build_wt_arguments` |
| `terminal/service.rs` | wt 启动、等待退出、结果判定；打开目录 | `TerminalLauncher` trait、`WindowsTerminalService`、`open_directory` |
| `terminal/mod.rs` | Tab 描述与结果类型 | `TerminalTabSpec`、`TerminalAvailability`、`TerminalLaunchResult` |
| `config/defaults.rs` | 默认五工作区 | `create_default()` |
| `config/migrator.rs` | 配置版本迁移 | `migrate()` |
| `config/lenient.rs` | 去注释与尾随逗号 | `normalize_json()` |
| `config/store.rs` | 读取 / 保存 / 备份 / 导入导出 / 旧配置迁移 | `ConfigStore`、`LegacyMigrationState` |
| `service.rs` | 启动编排与配置业务 | `WorkspaceService::{get_config, get_workspaces, start_workspaces, start_all_enabled, save_config, export_config, import_config, validate_workspace, check_availability}` |
| `logging.rs` | 文件日志 + 内存环形缓冲 + 推送回调 + 控制台输出 | `Logger`、`LogLevel`、`LogSink`、`LOG_EVENT` |
| `console.rs` | 调试控制台窗口（Win32 `AllocConsole` / `FreeConsole` / `WriteConsoleW`） | `ConsoleOutput` |

### Tauri 应用 crate（`src-tauri/src`）

| 文件 | 作用 |
|---|---|
| `main.rs` | Windows 子系统入口，调用 `termlauncher_lib::run()` |
| `lib.rs` | 注册 `tauri-plugin-dialog`、初始化 `AppState`、注册 14 个 Command |
| `state.rs` | 组装 `AppPaths` → `Logger`（事件转发）→ `ConfigStore` → `WorkspaceService`；提供 `runtime_info()` |
| `api.rs` | `#[tauri::command]` 定义；耗时启动/保存在 `spawn_blocking` 中执行 |

## 4. Tauri Command 接口

所有命令返回 `Result<T, AppError>`；`AppError` 序列化为可直接展示的中文字符串。

| Command | 参数 | 返回 | 说明 |
|---|---|---|---|
| `get_runtime_info` | — | `RuntimeInfo` | 数据目录、配置路径、wt 可用性、版本、旧配置迁移状态 |
| `check_terminal_availability` | `executable?: string` | `TerminalAvailability` | 检测 wt.exe 定位 |
| `get_config` | — | `WorkspaceConfig` | 读取完整配置（含 terminal/logLevel） |
| `get_workspaces` | — | `WorkspaceDefinition[]` | 按 Order、Id 排序 |
| `save_config` | `config` | `()` | 校验 → 备份 → 原子写入；同步日志级别 |
| `validate_workspace` | `workspace` | `ValidationReport` | 编辑弹窗与列表状态 |
| `validate_config` | — | `ConfigValidationReport` | 整体校验（含重复 Id / Order） |
| `start_workspaces` | `ids: string[]`, `force: boolean` | `LaunchResult` | 启动指定工作区（一次 wt 调用） |
| `start_all_enabled` | `force: boolean` | `LaunchResult` | 启动全部启用项 |
| `export_config` | `targetPath: string` | `()` | 目录自动创建 |
| `import_config` | `sourcePath: string` | `WorkspaceConfig` | 读取 + 迁移 + 校验 + 保存（先备份） |
| `open_directory` | `path: string` | `()` | 校验目录存在后调用 explorer |
| `get_logs` | — | `LogEntry[]` | 内存日志快照（≤500） |
| `clear_logs` | — | `()` | 清空内存日志缓冲 |

## 5. Event 通信

| 事件 | 方向 | 载荷 | 触发条件 |
|---|---|---|---|
| `log-entry` | Rust → Vue | `{ seq, time, level, message }` | 每次写入 Information 及以上日志 |

设计取舍：启动结果是请求/响应语义，使用 Command 返回值；只有“持续产生的日志”使用事件。前端先订阅事件，再拉取历史快照，按 `seq` 去重合并。

## 6. 数据流

### 启动应用

```text
Tauri setup
  → AppPaths::resolve()（TERMLANCHER_DATA_DIR 或 %APPDATA%\TermLauncher-Tauri）
  → Logger（sink = emit("log-entry")）
  → ConfigStore::load()
       ├─ 无新配置：尝试迁移 %APPDATA%\TermLauncher\config.json → 否则默认五工作区
       └─ 有配置：宽松 JSON 解析 → 版本迁移
  → WorkspaceService → app.manage(AppState)
React: listen(log-entry) → get_runtime_info → get_config → validate_workspace × N → 渲染
```

### 启动工作区

```text
Vue（启动全部/选中/单行）
  → invoke start_workspaces / start_all_enabled
  → spawn_blocking → WorkspaceService::start_core
      加载配置 → 排序 → 逐个：禁用跳过 / 校验阻断 / 投影 TabSpec
      → 无可用 Tab → 失败结果
      → WindowsTerminalService::launch
           locate wt.exe → build_wt_arguments → spawn → 轮询等待（≤10s）
  → LaunchResult → 成功 Toast；有失败项 → 结果对话框（逐项 ✓/✗ + wt 参数）
```

### 保存配置

```text
编辑弹窗：fromDraft（trim、标题回退、标签/Env 去重）
  → validate_workspace（Error 阻断）
  → save_config
      → validator.validate_config（整体 Error 阻断）
      → 备份旧配置（最多 10 份）
      → 写 config.json.tmp → rename 覆盖
      → Logger 级别同步
  → 前端 refresh：重新读取配置 + 逐行校验
```

## 7. 错误处理

- Rust：`AppError` 分类（配置读取/保存、启动、IO、参数），消息包含路径与原因；`Serialize` 为字符串。
- Tauri：`spawn_blocking` 的 `JoinError` 包装为对应业务错误，避免 panic 泄漏到 IPC。
- 前端：`errorMessage()` 统一提取；表单错误显示在弹窗底部，操作错误用 `ElMessage`，启动失败用结果对话框。
- 启动期错误：写入文件日志并在界面顶部横幅展示（配置加载失败可重试）。

## 8. 安全设计

| 项目 | 措施 |
|---|---|
| Capabilities | 仅 `core:default` + `dialog:default`；不使用 shell / fs / http 插件 |
| CSP | `default-src 'self'`，仅允许内联样式（Element Plus）与 IPC；开发期额外允许 `localhost:1420` / `ws://localhost:1420` |
| 外部进程 | 一律参数数组启动；wt 参数逐项生成，Tab 分隔符也是独立参数 |
| 命令注入 | 不拼接 shell 命令串；cmd 路径含双引号直接拒绝；PowerShell 路径单引号转义 |
| 路径 | 启动前校验绝对路径与目录存在；打开目录前检查 `is_dir` |
| 配置 | 保存前整体校验；备份 + 原子替换；旧配置只读迁移 |
| 对话框 | 导入/导出路径来自系统原生对话框（`plugin-dialog`），不开放任意 fs 权限 |

## 9. 并发与线程

- 所有 Command 为 `async`，避免阻塞主线程。
- 进程启动最多等待 10 秒，使用 `spawn_blocking` 隔离，不占用 async worker。
- 日志：`RwLock<LogLevel>`、`Mutex<VecDeque>`；写文件失败不影响业务。
- 配置读写为小文件同步 IO，在 blocking 线程中执行。

## 10. 测试策略

- Rust 63 项：模型序列化兼容、宽松 JSON、默认配置、备份/上限、版本迁移、旧配置迁移、`showConsole` 往返、校验错误码、EncodedCommand 往返、cmd 引号拒绝、wt 参数结构、启动编排（禁用/阻断/force/缺失 Id/终端失败）、日志缓冲与文件写入。
- 前端 13 项：草稿写回规则（trim/标题回退/标签与 Env 去重）、新建默认值、命令摘要、状态文案、响应式对象安全深拷贝。
- 未做：GUI 自动化与真实 wt 启动（任务要求不自动启动应用）。
