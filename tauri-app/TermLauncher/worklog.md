# TermLauncher 开发工作记录

> 只追加，不覆盖历史记录。

## 2026-11-27 初始移植：WPF → Tauri 2

### 任务目标

以 `F:\vsProj\CsharpProj\MyApp\TermLauncher`（WPF 入口 + Core/Infrastructure）为唯一功能来源，在 `F:\rust-proj\tauri-app\TermLauncher` 新建 Tauri 2 桌面应用，完整迁移工作区管理、Windows Terminal 多 Tab 启动、配置、校验、日志与设置功能，并保持配置格式与启动行为兼容。

### 完成内容

1. **原项目分析**：梳理 6 个项目结构、WPF 4 个界面区域、Core/Infrastructure 业务逻辑、54 个原测试与配置格式；确认 37 项 WPF 功能及 5 类命令的渲染规则。
2. **项目骨架**：`create-tauri-app`（Vue-TS）生成 Tauri 2.12 / Vue 3.5 / Vite 8 / TS 6；pnpm 管理前端，Cargo 管理 Rust；生成全套应用图标；配置窗口、CSP、NSIS 打包与最小权限。
3. **Rust 核心**：拆出 `src-tauri/core`（`term launcher-core`），实现模型、宽松 JSON、默认配置、版本迁移、备份/原子写、校验、EncodedCommand、cmd 初始化、wt 参数、wt/Shell 定位、进程等待、启动编排、日志（文件 + 环形缓冲 + 推送回调）。
4. **Tauri 装配**：`AppState` 组装 + 14 个 Command + `log-entry` 事件；启动/保存放入 `spawn_blocking`；错误统一为 `AppError`（序列化为中文消息）。
5. **前端**：Pinia 状态、API 封装、三视图（工作区/设置/日志）+ 编辑弹窗 + 启动结果弹窗；Tailwind 4 + Element Plus + Lucide；深/浅色主题；Ctrl+S 保存；导入/导出/打开数据目录；迁移提示横幅。
6. **数据迁移**：新数据目录 `%APPDATA%\TermLauncher-Tauri`；首次启动只读迁移 `%APPDATA%\TermLauncher\config.json`；旧文件不修改；失败时保留错误信息并回退默认配置。
7. **测试**：Rust 62 项、前端 13 项；`cargo fmt` / `clippy -D warnings` / `vue-tsc` / `vite build` / `tauri build` 全部通过。
8. **文档**：README、docs/migration.md、docs/architecture.md、docs/project_structure.md、本 worklog。

### 文件变更清单

**新增（主要）**

| 路径 | 用途 |
|---|---|
| `src-tauri/core/Cargo.toml`、`core/src/lib.rs` | 独立领域 crate（可脱离 Tauri 单测） |
| `core/src/models.rs` | 领域模型、序列化格式、结果类型 |
| `core/src/errors.rs` | 统一 `AppError`（Serialize） |
| `core/src/paths.rs` | 数据目录与旧配置路径 |
| `core/src/platform.rs` | Shell / wt.exe 定位 |
| `core/src/validation.rs` | 工作区与配置校验 |
| `core/src/init_script.rs` | pwsh / cmd 初始化参数构造 |
| `core/src/terminal/{mod,args,service}.rs` | Tab 描述、wt 参数、启动与等待 |
| `core/src/config/{mod,defaults,migrator,lenient,store}.rs` | 配置生成/迁移/宽松解析/存取 |
| `core/src/service.rs` | 启动编排与配置业务 |
| `core/src/logging.rs` | 文件日志、内存缓冲、LogSink |
| `src-tauri/src/{lib,state,api}.rs` | Tauri 装配、状态、14 个 Command |
| `src-tauri/tauri.conf.json`、`capabilities/default.json`、`icons/icon.svg` | 窗口/CSP/打包与权限、图标源 |
| `src/types.ts`、`src/api/index.ts` | 前后端类型与 IPC 封装 |
| `src/stores/{app,logs}.ts` | 应用与日志状态 |
| `src/lib/{display,workspaceDraft,constants}.ts` | 展示逻辑、草稿写回规则 |
| `src/lib/clone.ts` | JSON 深拷贝（Vue Proxy 不能 `structuredClone`） |
| `src/lib/*.test.ts` | 前端单元测试 |
| `src/components/{WorkspaceEditDialog,LaunchResultDialog}.vue` | 编辑与启动结果 |
| `src/views/{WorkspaceListView,SettingsView,LogsView}.vue` | 三个主视图 |
| `src/App.vue`、`src/style.css`、`src/composables/useTheme.ts` | 外壳、主题与样式 |
| `README.md`、`docs/migration.md`、`docs/architecture.md`、`docs/project_structure.md`、`worklog.md` | 项目文档 |

**修改**

| 路径 | 内容 |
|---|---|
| `package.json` | 版本 1.0.0；加入 element-plus / pinia / lucide / tailwind / vitest；脚本 test/typecheck |
| `vite.config.ts` | 接入 Tailwind 4 插件 |
| `index.html` | 中文语言、标题 TermLauncher |
| `src/main.ts` | Pinia + Element Plus + 暗色变量 + 主题初始化 |
| `src-tauri/Cargo.toml` | workspace + core 依赖；版本/描述；移除 opener；app 测试关闭 |
| `src-tauri/tauri.conf.json` | 产品名、窗口 1440×900、CSP、NSIS、图标 |

**删除**

| 路径 | 原因 |
|---|---|
| `src/assets/vue.svg`、`public/tauri.svg`、`public/vite.svg` | 脚手架占位资源，未被引用 |

**重命名/移动**：无。

### 重要方法与符号

- `WorkspaceService::start_core`：排序 → 禁用跳过 → 校验阻断 → 投影 `TerminalTabSpec` → 一次 `wt` 调用 → 逐项结果。
- `powershell::encode_init_script`：UTF-16LE + Base64；`build_init_script` 生成标题与命令脚本。
- `build_wt_arguments`：`-w 0`、`new-tab`、`--title`、`-d`、Tab 间独立 `;`。
- `ConfigStore::{load, save, import, export}`：首次生成/旧配置迁移；校验 → 备份 10 份 → 临时文件原子替换。
- `lenient::normalize_json`：字符串感知地去除注释与尾随逗号。
- `WorkspaceValidator`：错误码与 WPF 一致（`W_DIR_*`、`W_SHELL_*`、`W_*_NO_FILE`、`C_ID_DUPLICATE` 等）。
- `Logger`：`LogSink` 回调解耦 Tauri；`log-entry` 事件由 `state.rs` 桥接。
- 前端 `fromDraft` / `splitTags` / `dedupeEnvironmentVariables`：复刻 WPF `WriteBack`。

### 验证结果

| 检查 | 结果 |
|---|---|
| `cargo test -p termlauncher-core` | 62 passed / 0 failed |
| `pnpm test`（Vitest） | 13 passed（3 个文件） |
| `pnpm typecheck`（vue-tsc） | 通过 |
| `pnpm build` | 通过（CSS 386 KB / JS 1040 KB，gzip 334 KB） |
| `cargo fmt --all` | 已执行 |
| `cargo clippy --workspace --all-targets -- -D warnings` | 通过 |
| `pnpm tauri build` | 通过：首次 3m11s；修复 `structuredClone` 问题后重新构建 1m52s。最终 `F:\deps\cargo-target\release\termlauncher.exe`（5,197,312 字节）；NSIS `F:\deps\cargo-target\release\bundle\nsis\TermLauncher_1.0.0_x64-setup.exe`（1,863,987 字节） |

未验证：GUI 人工点测、真实启动 Windows Terminal（按任务要求不自动启动应用或外部程序）。

### 遇到的问题与解决

1. **Tauri 单元测试二进制启动失败**（`STATUS_ENTRYPOINT_NOT_FOUND`，0xC0000139）：Tauri 应用测试 exe 在 Windows 上无法解析 WebView2 入口点。解决：把业务逻辑拆到 `term launcher-core`，应用 crate 设 `[lib] test = false`，测试只跑 core。
2. **移除 opener 插件后构建失败**：capabilities 仍引用 `opener:default`。解决：权限改为仅 `core:default` + `dialog:default`。
3. **pnpm 12 frozen lockfile**：修改依赖范围后 `pnpm install` 报 `ERR_PNPM_OUTDATED_LOCKFILE`。解决：`pnpm install --no-frozen-lockfile` 更新锁文件。
4. **lucide-vue-next 版本漂移**：`pnpm add` 保留了 `^1.0.0`（已废弃），实际安装 0.577.0。解决：显式改为 `^0.577.0` 并重装。
5. **首次生成默认配置会被校验阻断**：原 WPF 依赖本机存在默认目录。解决：首次生成/迁移跳过整体校验，逐项校验交由界面展示；用户保存仍严格校验（已记入 migration.md）。
6. **`structuredClone` 无法克隆 Vue 响应式 Proxy**：初始化代码在 Store/视图中对 Pinia 状态使用 `structuredClone`，运行时会抛 `DataCloneError`（静态检查无法发现）。解决：新增 `src/lib/clone.ts` 的 `cloneData`（JSON 往返）并替换 4 处调用，补 1 项测试。

### 下一步任务

- 由用户授权后启动应用进行 GUI 点测（工作区增删改、启动、导入导出、主题）。
- 在装有 Windows Terminal 的目标机验证五类命令的真实启动效果。
- 如需减小前端体积，可改为 Element Plus 按需引入与路由级代码分割。

## 2026-11-27 增加调试控制台设置与 Element Plus 组件统一

### 任务目标

1. 在设置页新增“显示控制台窗口”，运行期申请/释放调试控制台，并把后端日志同步输出到该窗口。
2. 将 GUI 中可替换的自绘/原生控件统一替换为 Element Plus 组件，保持现有功能与交互语义。

### 完成内容

- 配置新增 `showConsole`（缺省 `false`，向后兼容），默认配置、导入导出与保存链路自动携带。
- 新增 `core/src/console.rs`：`AllocConsole` / `FreeConsole` / `WriteConsoleW`；仅释放本程序分配的控制台，避免影响外部终端。
- `Logger` 在写文件日志的同一路径写入控制台；启动时按配置应用，保存设置时即时生效，并在开启后输出一行提示。
- Element Plus 替换：
  - 侧栏 `el-menu` / `el-menu-item`，主题切换 `el-button`；
  - 横幅 `el-alert`（加载失败、迁移成功/失败）；
  - 卡片 `el-card`，表单 `el-form` / `el-form-item`；
  - 状态与启用列 `el-tag`，空状态 `el-empty`；
  - 启动结果 `el-timeline` + `el-collapse`；
  - 日志页卡片、计数标签、空状态；日志行保留控制台式自绘（等宽、级别配色）。
- 所有 `el-form` 增加 `@submit.prevent`，避免输入框回车提交表单导致 WebView 刷新。
- 文档同步：README、migration、architecture、project_structure。

### 文件变更清单

**新增**

| 路径 | 用途 |
|---|---|
| `src-tauri/core/src/console.rs` | 调试控制台窗口的分配、释放与 UTF-16 输出 |

**修改**

| 路径 | 主要修改 |
|---|---|
| `core/src/models.rs` | `WorkspaceConfig.show_console`（serde default） |
| `core/src/logging.rs` | `Logger` 持有 `ConsoleOutput`，`set_console_visible`，日志同时写控制台 |
| `core/src/service.rs` | 保存设置时应用日志级别与控制台开关；开启后输出提示行 |
| `core/src/lib.rs`、`core/Cargo.toml` | 注册 console 模块；Windows 目标引入 `windows-sys`（Console/Foundation） |
| `core/src/config/defaults.rs` | 默认配置补 `show_console: false` |
| `core/src/config/store.rs` | 新增 `showConsole` 往返测试；序列化断言；测试构造补字段 |
| `core/src/config/migrator.rs`、`validation.rs`、`service.rs` 测试 | 测试构造补 `show_console` |
| `src-tauri/src/state.rs` | 启动时应用 `showConsole` |
| `src/types.ts` | `WorkspaceConfig.showConsole` |
| `src/views/SettingsView.vue` | 控制台开关；`el-card`/`el-form`/`el-alert`/`el-tag` 重构 |
| `src/App.vue` | 侧栏 `el-menu`、主题 `el-button`、横幅 `el-alert` |
| `src/views/WorkspaceListView.vue` | `el-card`、`el-tag`、`el-empty` |
| `src/components/WorkspaceEditDialog.vue` | 基础字段 `el-form`/`el-form-item`；校验提示 `el-alert`；`@submit.prevent` |
| `src/components/LaunchResultDialog.vue` | `el-alert`、`el-timeline`、`el-collapse` |
| `src/views/LogsView.vue` | `el-card`、`el-tag`、`el-empty` |
| `src/style.css` | Element Plus 菜单/卡片/表单/标签样式；移除不再使用的 badge/nav/card 样式 |
| `src/lib/workspaceDraft.test.ts` | 配置样例补 `showConsole` |
| `README.md`、`docs/*.md` | 新设置、配置字段、组件与模块说明、测试数量 |

**删除**：无。
**重命名或移动**：无。

### 重要方法与符号

- `WorkspaceConfig.show_console`（JSON：`showConsole`）
- `ConsoleOutput::{set_visible, write_line}`
- `Logger::set_console_visible`
- `WorkspaceService::save_config`（保存后应用 `logLevel` 与 `showConsole`）
- 前端 `statusTagType`、`el-form @submit.prevent`

### 验证结果

| 检查 | 结果 |
|---|---|
| `cargo test -p termlauncher-core` | 63 passed / 0 failed（新增 `showConsole` 往返） |
| `cargo clippy --workspace --all-targets -- -D warnings` | 通过 |
| `cargo fmt --all` | 已执行 |
| `pnpm typecheck` | 通过 |
| `pnpm test` | 13 passed |
| `pnpm build` | 通过（CSS 383.25 KB / JS 1039.15 KB） |
| `pnpm tauri build` | 通过（1m58s）。最终 `F:\deps\cargo-target\release\termlauncher.exe`（5,198,336 字节）；NSIS `F:\deps\cargo-target\release\bundle\nsis\TermLauncher_1.0.0_x64-setup.exe`（1,865,132 字节） |

未验证：GUI 人工点测、控制台窗口的真实显示效果（按任务要求不自动启动应用）。

### 遗留问题

- 控制台窗口开关采用“保存设置后生效”，未提供独立即时预览按钮。
- 控制台仅输出日志文本，不接受输入（纯调试观察用途）。
- Element Plus 仍为全量引入，后续可按需引入减小体积。

