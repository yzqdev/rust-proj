# 项目结构

```text
TermLauncher/
├── index.html                     # WebView 入口（zh-CN、标题）
├── package.json                   # 前端脚本与依赖（pnpm 管理）
├── pnpm-lock.yaml                 # 前端锁文件
├── vite.config.ts                 # Vite 8 + Vue + Tailwind 4 插件；固定 1420 端口
├── vitest.config.ts               # Vitest 配置（src/**/*.test.ts）
├── tsconfig.json                  # 严格 TypeScript 配置
├── tsconfig.node.json             # Node 侧（Vite 配置）编译配置
├── README.md                      # 项目说明、命令、数据位置、安全边界
├── worklog.md                     # 开发工作记录（持续追加）
├── docs/
│   ├── migration.md               # 原 WPF 架构 / 功能清单 / 映射 / 差异 / 验证
│   ├── architecture.md            # 架构、模块、Command/Event、数据流、错误与安全
│   └── project_structure.md       # 本文件
├── src/                           # 前端
│   ├── main.ts                    # 创建 Vue、Pinia、Element Plus；初始化主题
│   ├── App.vue                    # 外壳：侧栏导航、横幅、视图切换、状态栏
│   ├── style.css                  # Tailwind 引入、设计令牌、Element Plus 与表格/日志样式
│   ├── types.ts                   # 与 Rust 模型对应的 TS 类型与常量
│   ├── types-ui.ts                # 视图键类型
│   ├── vite-env.d.ts              # Vite 类型声明
│   ├── api/
│   │   └── index.ts               # invoke 封装（14 个 Command）+ errorMessage
│   ├── composables/
│   │   └── useTheme.ts            # light/dark 主题（localStorage + prefers-color-scheme）
│   ├── stores/
│   │   ├── app.ts                 # 配置、工作区、逐行校验、启动、导入导出、状态文本
│   │   └── logs.ts                # 日志事件订阅、历史合并去重、清空
│   ├── lib/
│   │   ├── constants.ts           # 日志事件名（与 Rust 一致）
│   │   ├── clone.ts               # JSON 深拷贝（Vue Proxy 不能 structuredClone）
│   │   ├── clone.test.ts          # 深拷贝测试
│   │   ├── display.ts             # 命令摘要、校验状态文案、命令类型标签
│   │   ├── display.test.ts        # 上述纯函数测试
│   │   ├── workspaceDraft.ts      # 编辑草稿 ↔ 领域对象（trim/回退/去重/新建默认值）
│   │   └── workspaceDraft.test.ts # 草稿规则测试
│   ├── components/
│   │   ├── WorkspaceEditDialog.vue# 编辑弹窗：基础字段、命令、环境变量、校验、保存
│   │   └── LaunchResultDialog.vue # 启动结果明细（逐项结果 + wt 参数）
│   └── views/
│       ├── WorkspaceListView.vue  # 工作区列表：启动/选中/添加/编辑/打开目录/删除
│       ├── SettingsView.vue       # WT 选项、日志级别、配置路径、导入导出、数据目录
│       └── LogsView.vue           # 实时日志、自动滚动、清空
└── src-tauri/
    ├── Cargo.toml                 # Workspace 根 + Tauri 应用 crate
    ├── Cargo.lock                 # Rust 锁文件
    ├── build.rs                   # tauri-build
    ├── tauri.conf.json            # 产品名、窗口、CSP、打包（NSIS）、图标
    ├── capabilities/
    │   └── default.json           # 仅 core:default + dialog:default
    ├── icons/                     # 应用图标（icon.svg 为源，其余由 tauri icon 生成）
    ├── core/                      # term launcher-core（不依赖 Tauri）
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs             # 模块声明
    │       ├── models.rs          # 领域模型 / 序列化格式 / 结果类型
    │       ├── errors.rs          # AppError（Serialize）
    │       ├── paths.rs           # AppPaths（数据目录、旧配置路径）
    │       ├── platform.rs        # ShellLocator、wt.exe 定位、PATH 搜索
    │       ├── validation.rs      # 工作区 / 配置校验
    │       ├── init_script.rs     # pwsh / cmd 初始化命令构造
    │       ├── service.rs         # WorkspaceService 启动编排与配置业务
    │       ├── logging.rs         # Logger（文件 + 缓冲 + sink + 控制台）
    │       ├── console.rs         # 调试控制台窗口（AllocConsole/WriteConsoleW）
    │       ├── config/
    │       │   ├── mod.rs
    │       │   ├── defaults.rs    # 默认五工作区
    │       │   ├── migrator.rs    # 版本迁移
    │       │   ├── lenient.rs     # JSON 注释 / 尾逗号归一化
    │       │   └── store.rs       # 配置读取/保存/备份/导入导出/旧配置迁移
    │       └── terminal/
    │           ├── mod.rs         # TabSpec / Availability / LaunchResult
    │           ├── args.rs        # wt 参数数组
    │           └── service.rs     # wt 启动、等待、open_directory
    └── src/                       # Tauri 应用
        ├── main.rs                # Windows 入口
        ├── lib.rs                 # Builder、插件、setup、Command 注册
        ├── state.rs               # AppState 装配与 runtime_info
        └── api.rs                 # 14 个 #[tauri::command]
```

## 核心文件职责

### 前端

| 文件 | 说明 |
|---|---|
| `src/stores/app.ts` | 唯一配置状态源：`bootstrap` 加载运行信息与配置，`validateAll` 并行校验，`saveConfig` 保存后重新加载，`start` 封装启动与状态文本，`saveWorkspace/deleteWorkspace` 执行增删。 |
| `src/stores/logs.ts` | 先订阅 `log-entry` 再拉取历史，按 `seq` 合并去重并裁剪到 500 条。 |
| `src/lib/workspaceDraft.ts` | `toDraft` / `fromDraft` 实现与 WPF `WriteBack` 相同的清洗规则；`createNewWorkspace` 复刻「添加」默认值。 |
| `src/lib/display.ts` | `displayCommand` 复刻列表命令摘要；`describeValidation` 复刻状态列；`formatValidationMessage` 复刻编辑弹窗提示。 |
| `src/views/WorkspaceListView.vue` | 表格、勾选、当前行、工具栏操作、删除确认、启动结果弹窗挂载。 |
| `src/components/WorkspaceEditDialog.vue` | 全字段编辑、目录选择、命令/环境变量增删、校验、保存前阻断、Ctrl+S。 |
| `src/views/SettingsView.vue` | WT 选项、日志级别、调试控制台开关；wt 检测；配置导入/导出；打开数据目录；迁移状态提示。 |

### 后端

| 文件 | 说明 |
|---|---|
| `core/src/service.rs` | `start_core`：排序 → 禁用跳过 → 校验阻断 → 投影 Tab → 一次性启动 → 汇总每个工作区结果。 |
| `core/src/init_script.rs` | `powershell::build_init_script` 生成 `$Host.UI.RawUI.WindowTitle=...; & '...' ...`；`encode_init_script` 生成 UTF-16LE Base64。 |
| `core/src/terminal/args.rs` | 生成 `-w 0 new-tab --title T -d D shell ...` 参数数组，Tab 间插入独立 `;`。 |
| `core/src/terminal/service.rs` | 定位 wt → 启动 → 50ms 轮询等待（10s 超时）→ 依据退出码给出结果。 |
| `core/src/config/store.rs` | 首次生成/旧配置迁移；保存时校验、备份、临时文件原子替换；导入导出。 |
| `core/src/config/lenient.rs` | 状态机去 `//`、`/* */` 注释与尾随逗号，字符串内部保持原样。 |
| `core/src/validation.rs` | 逐项校验并生成与 WPF 相同的错误码；目录/Shell 为 Error，文件缺失为 Warning。 |
| `src/state.rs` | 创建 Logger（事件 sink）、Validator、ConfigStore、TerminalService、WorkspaceService，并暴露 `runtime_info`。 |
| `src/api.rs` | IPC 边界；启动/保存/导入导出/校验放入 `spawn_blocking`。 |

## 构建产物

| 内容 | 位置 |
|---|---|
| 前端产物 | `dist/`（`pnpm build`） |
| Rust 调试 / 发布 | `src-tauri/target/`（若设置了 `CARGO_TARGET_DIR`，则为该目录） |
| NSIS 安装包 | `target/release/bundle/nsis/` |
