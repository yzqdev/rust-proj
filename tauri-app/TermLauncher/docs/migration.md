# 迁移文档：WPF → Tauri 2

## 1. 原项目

| 项 | 内容 |
|---|---|
| 路径 | `F:\vsProj\CsharpProj\MyApp\TermLauncher` |
| 解决方案 | `TermLauncher.slnx`（6 个项目） |
| 技术栈 | .NET 11（`net11.0-windows`）、WPF、CommunityToolkit.Mvvm 8.4.2、HandyControl 3.5.1、Microsoft.Extensions.Hosting 10 |
| 入口 | WPF 图形界面（`Workspace.Wpf`）+ System.CommandLine 命令行（`Workspace.Cli`），共享 `Workspace.Core`（领域）与 `Workspace.Infrastructure`（系统交互） |
| 配置 | `%APPDATA%\TermLauncher\config.json`（camelCase JSON、PascalCase 枚举名、跳过 null） |

> 说明：原目录内还包含 Avalonia 与 Reactor 两个实验性入口。本次移植以 **WPF 入口 + Core/Infrastructure 业务逻辑** 为依据；Avalonia / Reactor 不作为功能来源。

### 原 WPF 分层

```text
Workspace.Core          领域模型、配置迁移、命令/参数构造、校验、启动编排
Workspace.Infrastructure 进程启动（ArgumentList）、wt.exe / Shell 定位、JSON 配置与备份、文件日志
Workspace.Wpf           MVVM：MainWindow 外壳 + 工作区列表 / 编辑窗口 / 设置页 / 日志页
```

---

## 2. 功能清单与迁移映射

原 WPF 侧功能共 **37 项**，全部迁移；另新增 2 项：深色/浅色主题、调试控制台窗口。

| # | 原 WPF 功能 | 原始实现位置 | 新实现位置 | 技术 | 状态 |
|---|---|---|---|---|---|
| 1 | 主窗口 + 三页导航（工作区/设置/日志） | `Views/MainWindow.xaml`、`ViewModels/MainViewModel.cs` | `src/App.vue` | Vue 3 | 已迁移 |
| 2 | 工作区列表加载与排序（Order、Id） | `WorkspaceListViewModel.InitializeAsync/ReloadItemsAsync` | `src/stores/app.ts`、`core/src/service.rs` | Rust + Vue | 已迁移 |
| 3 | 行内校验状态（通过/警告/未通过） | `WorkspaceListViewModel.ReloadItemsAsync` | `src/lib/display.ts`、`WorkspaceListView.vue` | Rust + Vue | 已迁移 |
| 4 | 启动全部启用工作区 | `StartAllCommand` | `api::start_all_enabled` | Rust | 已迁移 |
| 5 | 启动勾选工作区 | `StartSelectedCommand` | `api::start_workspaces` | Rust | 已迁移 |
| 6 | 单行启动 | `StartOneCommand` | `api::start_workspaces` | Rust | 已迁移 |
| 7 | 刷新配置 | `RefreshCommand` | `app.refresh()` | Rust + Vue | 已迁移 |
| 8 | 添加工作区（默认 Id/名称/目录/顺序） | `AddCommand` | `createNewWorkspace` + 编辑弹窗 | Vue | 已迁移 |
| 9 | 编辑工作区（全部字段） | `WorkspaceEditWindow.xaml` | `WorkspaceEditDialog.vue` | Vue | 已迁移 |
| 10 | 删除工作区（二次确认） | `DeleteCommand` | `app.deleteWorkspace` + `ElMessageBox` | Vue + Rust | 已迁移 |
| 11 | 打开工作目录 | `OpenDirectoryCommand` | `api::open_directory` | Rust | 已迁移 |
| 12 | 目录浏览选择 | `BrowseDirectoryCommand`（OpenFolderDialog） | `plugin-dialog` 目录选择 | Tauri 插件 | 已迁移 |
| 13 | 初始化命令增删改（类型/文件/参数/命令） | `WorkspaceEditViewModel.Commands` | `WorkspaceEditDialog.vue` + `workspaceDraft.ts` | Vue + Rust | 已迁移 |
| 14 | 环境变量增删改 | `WorkspaceEditViewModel.EnvironmentVariables` | 同上 | Vue + Rust | 已迁移 |
| 15 | 编辑弹窗「校验」按钮 | `ValidateCommand` | `api::validate_workspace` | Rust | 已迁移 |
| 16 | 保存前校验（Error 阻断） | `SaveCommand` | `api::validate_workspace` + `save_config` | Rust | 已迁移 |
| 17 | 标签解析、标题回退、Env 去重 | `WriteBack` | `fromDraft` / `splitTags` / `dedupeEnvironmentVariables` | TS | 已迁移 |
| 18 | 设置：wt.exe 路径 / 默认 Shell / 复用窗口 / 保持打开 | `SettingsPage.xaml`、`SettingsViewModel` | `SettingsView.vue` + `save_config` | Vue + Rust | 已迁移 |
| 19 | 设置：日志级别（保存即生效） | `FileLoggerProvider.SetMinimumLevel` | `WorkspaceService::save_config` → `Logger::set_level_from_str` | Rust | 已迁移 |
| 20 | 设置：配置文件路径展示 | `SettingsViewModel.ConfigPath` | `RuntimeInfo.configPath` | Rust | 已迁移 |
| 21 | 日志页实时展示（500 条） | `UiLogSink`、`LogPage.xaml` | `logging.rs` + `log-entry` 事件 + `LogsView.vue` | Rust + Vue | 已迁移 |
| 22 | 日志页清空显示 | `LogViewModel.Clear` | `api::clear_logs` | Rust | 已迁移 |
| 23 | 状态栏 + 忙碌进度 | 各页面 `StatusBar` / `IsBusy` | 全局 footer + `busy` | Vue | 已迁移 |
| 24 | 启动结果明细对话框 | `WorkspaceListViewModel.StartAsync` | `LaunchResultDialog.vue` | Vue | 已迁移 |
| 25 | 首次启动生成默认五工作区 | `DefaultWorkspaceCatalog` | `core/src/config/defaults.rs` | Rust | 已迁移 |
| 26 | 保存校验 + 备份 10 份 + 原子替换 | `JsonWorkspaceConfigStore.SaveAsync` | `core/src/config/store.rs` | Rust | 已迁移 |
| 27 | 配置版本迁移（v1） | `ConfigMigrator` | `core/src/config/migrator.rs` | Rust | 已迁移 |
| 28 | JSON 宽松读取（注释/尾逗号/未知字段） | `JsonSerializerOptions` | `core/src/config/lenient.rs` | Rust | 已迁移 |
| 29 | 启动编排（禁用跳过、校验阻断、force） | `WorkspaceService.StartCoreAsync` | `core/src/service.rs` | Rust | 已迁移 |
| 30 | 五种命令类型渲染 | `PowerShellInitBuilder` / `CmdInitBuilder` | `core/src/init_script.rs` | Rust | 已迁移 |
| 31 | UTF-16LE Base64 EncodedCommand | `PowerShellInitBuilder.EncodeInitScript` | 同上 + `base64` | Rust | 已迁移 |
| 32 | cmd Shell `/k` 初始化 | `CmdInitBuilder` | 同上 | Rust | 已迁移 |
| 33 | wt 参数数组（`-w 0` / `new-tab` / `--title` / `-d` / `;`） | `WindowsTerminalArgumentBuilder` | `core/src/terminal/args.rs` | Rust | 已迁移 |
| 34 | wt.exe / Shell 定位 | `WindowsTerminalLocator` / `ShellLocator` | `core/src/platform.rs` | Rust | 已迁移 |
| 35 | 进程等待退出（10s 超时、退出码判断） | `ProcessLauncher` | `core/src/terminal/service.rs` | Rust | 已迁移 |
| 36 | 文件日志按天滚动保留 14 天 | `FileLoggerProvider` | `core/src/logging.rs` | Rust | 已迁移 |
| 37 | 应用启动/退出生命周期 | `App.xaml.cs`（Generic Host） | `src/lib.rs`（Tauri setup/run） | Rust | 已迁移 |
| 38 | 深色 / 浅色主题 | 原项目无 | `useTheme.ts` + Tailwind/Element Plus 暗色变量 | Vue | 新增 |
| 39 | 显示调试控制台窗口（设置项） | 原项目无 | `core/src/console.rs` + `SettingsView.vue` | Rust + Vue | 新增 |

### 原 CLI 入口（不属于 WPF 界面）

原项目另有 `Workspace.Cli`（`start` / `list` / `validate` / `add` / `edit` / `remove` / `export` / `import` / `config show|path`）。本次交付为桌面应用，**未移植独立 CLI 可执行文件**；其中与配置资产相关的能力已并入设置页：

- 导入配置（`workspace import` 等价）→ 设置页「导入配置」
- 导出配置（`workspace export` 等价）→ 设置页「导出配置」
- 整体校验（`workspace validate` 等价）→ 后端 `validate_config`（当前由前端在加载时逐项校验；整体接口已暴露）

未迁移：CLI 命令行解析与终端交互输出（不属于 WPF 程序功能）。

---

## 3. 行为一致性说明

| 行为 | 说明 |
|---|---|
| 启动参数 | 与 WPF 完全相同：`-w 0`（可关）、`new-tab --title <标题> -d <目录> <shell> [Shell 参数] -NoExit -EncodedCommand <base64>`；Tab 间以 `;` 分隔 |
| 命令渲染 | Executable/Script 用 `& '路径'`（单引号转义 `'`→`''`）；ShellCommand/PSFunction 原样执行；cmd 用 `/k` 或 `/c` + `title … & …` |
| 编码 | UTF-16LE + 标准 Base64，与 `[Text.Encoding]::Unicode` 等价 |
| 校验 | 错误码、严重性、阻断规则一致（`W_DIR_*`、`W_SHELL_*`、`W_*_NO_FILE`、`W_*_MISSING`、`W_PS_FUNC_IN_CMD`、`C_ID_DUPLICATE`、`C_ORDER_DUPLICATE` 等） |
| 配置格式 | camelCase + PascalCase 枚举名 + null 省略；同时兼容文档示例中的小写枚举（`executable`/`script`/`shell`/`psfunction`） |
| 配置写入 | 校验 → 备份（`config-yyyyMMdd-HHmmss.json`，最多 10 份）→ `config.json.tmp` → 原子替换 |
| 启动结果 | 每个工作区一条记录；校验失败、禁用、未找到 Id、wt 启动失败均单独说明 |
| 日志 | 文件级别运行时生效；界面日志仅 Information 及以上，最多 500 条 |

---

## 4. 数据迁移

- 新程序数据目录：`%APPDATA%\TermLauncher-Tauri`（**独立**，避免与 WPF 版互相覆盖）。
- 首次启动且新目录**无** `config.json` 时：
  1. 若存在 `%APPDATA%\TermLauncher\config.json`，读取并按版本迁移后写入新目录；
  2. 原文件保持只读、不修改；
  3. 迁移成功在界面顶部提示；失败则记录日志、在界面提示错误，并生成默认配置；
  4. 不需要迁移时也可在设置页手动「导入配置」。
- 可用 `TERMLANCHER_DATA_DIR` 覆盖数据目录（测试/便携场景）。

---

## 5. 已知差异与取舍

1. **首次生成/迁移不整体校验**：WPF 版 `SaveAsync` 会校验整体配置，默认五工作区若目录不存在会导致首次启动失败。新实现在“首次生成默认配置/旧配置迁移”时跳过整体校验（逐工作区校验在列表页展示），避免新机器无法启动；用户保存配置时仍严格校验。
2. **环境变量不注入进程**：与 WPF 版一致，`environmentVariables` 只保存与编辑，不参与启动脚本（编辑弹窗内有说明）。这是原实现的既有缺口，未擅自改变行为。
3. **无 force 入口**：WPF 界面同样没有 `--force`；后端启动服务保留 `force` 参数（API 已支持），界面按原行为只做阻断。
4. **独立 CLI 未移植**：见上文；桌面应用为唯一入口。
5. **数据目录不同**：日志、备份、配置均在新目录；路径在设置页可见。
6. **UI 重设计**：布局、控件样式、主题为 Web 技术重建，功能与交互语义保持一致；新增深色主题、Ctrl+S 保存、双击行编辑。
7. **窗口标题/图标**：改为 `TermLauncher — 工作区管理` 与新图标。
8. **配置弹窗术语**：沿用 WPF 的中文字段名；命令类型在下拉框中以中文说明展示。
9. **PowerShell 标题转义**：沿用原实现的 `"..."` 双引号 + 反引号转义；未额外处理 `$` 插值（保持行为一致）。
10. **校验并行化**：列表逐行校验由顺序执行改为并行请求，结果一致、刷新更快。
11. **跨机器导入**：导入配置会执行目录与 Shell 校验（与 WPF 一致），若配置中的目录/命令在本机不存在，会被拒绝或降级为警告；请先在目标机准备好对应目录，或修改后再导入。
12. **默认新建目录**：新工作区的工作目录取应用当前工作目录（与 WPF 的 `Environment.CurrentDirectory` 一致）。
13. **新增配置字段 `showConsole`**：布尔值，缺省 `false`，旧配置无需迁移；WPF 版读取时会忽略该未知字段。

---

## 6. 测试与验证结果

| 检查 | 结果 |
|---|---|
| `cargo test -p termlauncher-core` | 63 项通过（模型序列化、宽松 JSON、配置备份/迁移、showConsole 往返、校验、EncodedCommand、wt 参数、启动编排、日志） |
| `pnpm test`（Vitest） | 13 项通过（草稿写回规则、命令摘要、状态文案、JSON 深拷贝） |
| `pnpm typecheck` / `pnpm build` | 通过 |
| `cargo fmt --all` | 已格式化 |
| `cargo clippy --workspace --all-targets -- -D warnings` | 通过 |
| `pnpm tauri build` | 通过（最新构建含调试控制台与 Element Plus 统一，1m58s）。release 程序：`F:\deps\cargo-target\release\termlauncher.exe`（5,198,336 字节）；NSIS 安装包：`F:\deps\cargo-target\release\bundle\nsis\TermLauncher_1.0.0_x64-setup.exe`（1,865,132 字节） |

未执行：GUI 人工点测、真实启动 Windows Terminal（按任务要求不自动启动应用/外部程序）。
