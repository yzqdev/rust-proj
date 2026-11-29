# TermLauncher（Tauri 2 版）

Windows 工作区管理与 **Windows Terminal 命令启动平台**。由 PowerShell 脚本 `Start-WindowsTerminal`（别名 `term`）演进而来：一次启动 Windows Terminal，在同一窗口内创建多个 Tab，每个 Tab 拥有独立标题、工作目录与初始化命令。

本项目是原 WPF 程序（`F:\vsProj\CsharpProj\MyApp\TermLauncher\src\Workspace.Wpf`）的完整移植，使用 **Tauri 2 + Rust + Vue 3 + TypeScript** 重新实现，核心业务规则、配置格式与启动行为保持兼容。

## 功能

- **工作区启动**：把一组工作区一次性启动为 Windows Terminal 多 Tab（`wt -w 0 new-tab … ; new-tab …`），保留窗口复用与 `-NoExit` 行为。
- **五种命令类型**：`executable`（直接 exe）、`script`（bat/cmd/ps1）、`shell`（Shell 命令）、`psfunction`（PowerShell Profile 函数）、`none`（仅打开目录）。
- **编码传参**：沿用 UTF-16LE Base64 + `-EncodedCommand`，规避 PS→wt→pwsh 引号传递链截断；中文标题、含空格目录与特殊字符均以参数数组传递，不拼接整条命令字符串。
- **配置管理**：`%APPDATA%\TermLauncher-Tauri\config.json`，首次启动自动生成默认五工作区；保存前校验、覆盖前自动备份（保留最近 10 份）、临时文件原子替换、版本迁移、导入导出。
- **校验**：目录 / Shell / 命令完整性 / Id 唯一性等；目录与 Shell 问题阻断启动，文件缺失降级为警告。
- **日志**：文件日志按天滚动（保留 14 天）+ 界面日志页实时展示（最多 500 条）。
- **调试控制台**：设置页可开启独立控制台窗口，实时输出与文件日志相同的文本（Win32 `AllocConsole` + `WriteConsoleW`），默认关闭。
- **现代桌面 UI**：深色 / 浅色主题、紧凑表格、编辑弹窗、启动结果明细、键盘操作（Esc 关闭弹窗、Ctrl+S 保存）。

## 技术栈

| 层 | 技术 |
|---|---|
| 桌面容器 | Tauri 2.x（Rust 1.100 stable，Edition 2024） |
| 后端 | Rust：serde / serde_json、chrono、thiserror、base64 |
| 前端 | Vue 3.5 + TypeScript 6 + Vite 8 |
| 状态与路由 | Pinia（跨视图共享状态）；单窗口三视图，无需 Vue Router |
| UI | Tailwind CSS 4 + Element Plus 2 + Lucide 图标 |
| 测试 | Rust 内置测试（63 项）、Vitest（13 项） |

## 环境要求

- Windows 10 及以上（x64），WebView2 Runtime（Windows 10/11 通常已内置）。
- Windows Terminal（`wt.exe`），默认工作区与启动功能依赖它。
- PowerShell 7（`pwsh`）；`Start-CrawlerDouyin` 等 Profile 函数需要默认加载 Profile。
- 开发环境：Node.js 26 + pnpm 12、Rust stable（本机 1.100.0）、Tauri CLI（随依赖安装）。

## 安装与开发

```powershell
pnpm install            # 安装前端依赖
pnpm tauri dev          # 开发模式（会启动应用）
```

后端单元测试（不启动 GUI、不启动 wt.exe）：

```powershell
cd src-tauri
cargo test -p termlauncher-core
```

前端测试与类型检查：

```powershell
pnpm test               # Vitest
pnpm typecheck          # vue-tsc --noEmit
pnpm build              # 类型检查 + 生产前端构建
```

## 生产构建

```powershell
pnpm tauri build        # 生成 release 程序并打包 NSIS 安装包
```

产物位于 `src-tauri/target/release/`（若配置了全局 `CARGO_TARGET_DIR`，则位于该目录）。安装包位于 `target/release/bundle/nsis/`。

## 数据与配置

| 内容 | 路径 |
|---|---|
| 配置文件 | `%APPDATA%\TermLauncher-Tauri\config.json` |
| 自动备份 | `%APPDATA%\TermLauncher-Tauri\backups\config-yyyyMMdd-HHmmss.json`（保留 10 份） |
| 文件日志 | `%APPDATA%\TermLauncher-Tauri\logs\log-yyyyMMdd.log`（保留 14 天） |
| WPF 版旧配置 | `%APPDATA%\TermLauncher\config.json`（**只读**；首次启动且新目录无配置时自动迁移） |

新旧程序使用独立数据目录，互不覆盖。可用环境变量 `TERMLANCHER_DATA_DIR` 覆盖数据目录（调试或测试用）。

## 项目结构（简）

```text
TermLauncher/
├── src/                    # Vue 前端（视图、组件、Pinia、API 封装）
├── src-tauri/
│   ├── core/               # 与 Tauri 无关的领域逻辑（可独立测试）
│   ├── src/                # Tauri 装配：Command、事件桥接、状态
│   └── tauri.conf.json     # 窗口、打包、CSP 配置
├── docs/                   # 迁移、架构、目录说明
└── worklog.md              # 开发工作记录
```

完整说明见 [docs/project_structure.md](docs/project_structure.md)。

## 安全边界

- 仅开放 `core:default` 与 `dialog:default` 能力；未启用 Shell、文件系统、HTTP 等插件权限。
- 外部进程一律以参数数组启动（`std::process::Command`），不做 shell 字符串拼接。
- 启动前校验工作目录、Shell 与命令字段；校验 Error 阻断启动。
- 配置写入采用临时文件 + 原子替换，覆盖前自动备份。
- 不自动安装程序、不修改 PowerShell Profile、不以管理员身份运行。

## 文档

- [docs/migration.md](docs/migration.md)：原 WPF 架构、功能清单、新旧映射、差异与已知问题
- [docs/architecture.md](docs/architecture.md)：整体架构、模块划分、Command / Event、数据流、错误处理
- [docs/project_structure.md](docs/project_structure.md)：完整目录树与核心文件说明
- [worklog.md](worklog.md)：开发过程与验证记录
