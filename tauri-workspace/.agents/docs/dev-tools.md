# 开发工具与环境

本文件整理 Tauri 开发涉及的工具：用途、安装方式、常用命令与本机状态。工具版本以 `.agents/docs/environment.md` 为准；标注"未安装"的工具不要假设可直接使用。

## 一、Rust 工具链

| 工具 | 用途 | 安装 / 检查 | 常用命令 |
|---|---|---|---|
| rustup | 管理 Rust 版本与 target | 本机已安装 | `rustup show`、`rustup update`、`rustup target add x86_64-pc-windows-msvc` |
| cargo | 构建、测试、依赖管理 | 随 Rust 安装（1.100.0） | `cargo check`、`cargo build --release`、`cargo test`、`cargo tree` |
| rustfmt | 格式化 | `rustup component add rustfmt` | `cargo fmt --all`、`cargo fmt --all -- --check` |
| clippy | 静态检查 | `rustup component add clippy` | `cargo clippy --all-targets -- -D warnings` |
| rust-analyzer | IDE 语言服务 | VS Code 扩展或 RustRover 内置 | 编辑器自动使用 |

target 说明：

- Windows 桌面构建使用 `x86_64-pc-windows-msvc`。
- 需要 ARM64 Windows 时安装 `aarch64-pc-windows-msvc`，并确认 Visual Studio 安装对应工具集。
- 跨平台构建通常在 CI 或目标平台进行，不在 Windows 上强行交叉编译 macOS/Linux。

## 二、Cargo 子工具

| 工具 | 用途 | 安装 | 备注 |
|---|---|---|---|
| `cargo tree` | 依赖树、重复依赖 | Cargo 内置 | 排查体积与版本冲突 |
| `cargo-expand` | 展开宏 | `cargo install cargo-expand` | 查看 `#[tauri::command]`、`generate_handler!` 展开结果 |
| `cargo-audit` | 依赖漏洞扫描 | `cargo install cargo-audit` | `cargo audit` |
| `cargo-deny` | 许可证、来源、漏洞策略 | `cargo install cargo-deny` | 适合 CI 门禁 |
| `cargo-nextest` | 更快的测试运行器 | `cargo install cargo-nextest` | `cargo nextest run`，与 `cargo test` 输出不同 |
| `cargo-llvm-cov` | 覆盖率 | `cargo install cargo-llvm-cov` | 需要 LLVM 工具；Windows 配置成本较高 |
| `cargo-watch` | 文件变化自动执行 | `cargo install cargo-watch` | 维护状态需确认；`tauri dev` 已自带监听，通常不必额外用 |
| `cargo-bloat` | 二进制体积分析 | `cargo install cargo-bloat` | `cargo bloat --release --crates` |
| `cargo-flamegraph` | 火焰图 | `cargo install flamegraph` | Windows 需要额外性能工具，按平台验证 |
| `bacon` | 后台检查 | `cargo install bacon` | 第三方工具，可选 |

这些工具不是项目依赖，安装到用户 Cargo bin 目录；团队项目应在文档中写明版本或通过 `cargo install --locked` 固定。

## 三、编辑器与 IDE

### VS Code

推荐扩展：

| 扩展 | 作用 |
|---|---|
| rust-analyzer | Rust 语言服务 |
| Tauri（`tauri-apps.tauri-vscode`） | 命令提示、配置辅助 |
| Even Better TOML | `Cargo.toml` 等 TOML 文件（`tauri.conf.json` 是 JSON，由编辑器的 schema 提示支持） |
| Vue - Official | Vue 3 语法与类型 |
| ESLint / Prettier | 前端检查与格式化 |
| Tailwind CSS IntelliSense | Tailwind 类名提示 |

### RustRover / IntelliJ IDEA

- 使用内置 Rust 插件或独立 RustRover。
- 前端部分可用 WebStorm 能力或 VS Code 配合。
- 注意 IDE 的 Cargo 与终端 Cargo 版本一致；本机以 `rustc 1.100.0` 为准。

## 四、Windows 构建依赖

| 组件 | 用途 | 检查 |
|---|---|---|
| Visual Studio Build Tools / VS Professional | MSVC 编译器、链接器 | 本机为 VS Professional 2026，路径见 `environment.md` |
| Windows 10/11 SDK | Windows API 头与库 | 随 VS 安装 |
| WebView2 Runtime | 运行 Tauri 应用 | 本机 158.0.4370.45 |
| NSIS | 生成 `.exe` 安装包 | `tauri build` 首次可能自动下载 |
| WiX Toolset | 生成 `.msi` | `tauri build --bundles msi` 时使用 |

常见问题：

- `link.exe not found`：未安装 C++ 工作负载或终端环境未刷新。
- WebView2 缺失：安装 Evergreen Runtime，或使用离线安装模式。
- 安装包生成失败：先 `pnpm tauri build --no-bundle` 确认编译通过。

## 五、前端工具

| 工具 | 用途 | 本机状态 | 命令 |
|---|---|---|---|
| Node.js | 运行 Vite、CLI | 26.13.0 | `node -v` |
| pnpm | 包管理 | 12.18.0 | `pnpm install`、`pnpm add`、`pnpm tauri dev` |
| Vite | 开发服务器与构建 | 随项目安装 | `pnpm dev`、`pnpm build` |
| TypeScript | 类型检查 | 随项目安装 | `pnpm typecheck`（脚本名以项目为准） |
| ESLint / Prettier | 代码检查与格式化 | 随项目安装 | `pnpm lint`、`pnpm format` |
| Vitest | 单元测试 | 随项目安装 | `pnpm test` / `pnpm vitest run` |

注意：Tauri CLI 通过项目依赖提供，使用 `pnpm tauri`；本机没有全局 `cargo tauri`。

## 六、调试工具

| 工具 | 用途 | 说明 |
|---|---|---|
| WebView2 DevTools | 调试 Windows 前端 | 调试构建右键检查 |
| WebView2 远程调试 | 用浏览器调试 | `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222` |
| Chrome / Edge DevTools | 前端性能与网络 | 仅用于远程调试或普通 Web 调试 |
| Windows Terminal | 终端 | 配合 PowerShell 7 |
| PowerShell 7（pwsh） | 脚本与命令 | 本机 7.6.9，文档统一使用 pwsh |
| `pnpm tauri info` | 环境诊断 | 提交 issue 时附上 |
| `tracing` / `tauri-plugin-log` | 运行日志 | 见 `tauri-debug` Skill |

## 七、数据库工具

| 工具 | 用途 | 说明 |
|---|---|---|
| DB Browser for SQLite | 查看/编辑 `.db` 文件 | 图形化，适合调试 |
| SQLiteStudio | 图形化 SQLite 客户端 | 可选 |
| `sqlite3` CLI | 命令行查询 | 是否安装需现场确认，不假设存在 |
| `EXPLAIN QUERY PLAN` | 查询计划 | 在 SQL 客户端或代码中执行 |

调试数据库时先复制一份数据库文件，避免直接在用户数据上做破坏性操作。

## 八、版本控制与 CI

| 工具 | 用途 | 说明 |
|---|---|---|
| Git | 版本控制 | 本机 2.55.0.windows.2；遵守 `.agents/docs/git_guide.md` |
| GitHub Actions | 多平台构建与发布 | 配合 `tauri-apps/tauri-action` |
| `pnpm-lock.yaml` | 前端依赖锁定 | 提交到仓库 |
| `Cargo.lock` | Rust 依赖锁定 | 应用项目提交；库项目按团队约定 |

## 九、工具选择原则

1. 本机已有的工具优先使用，不重复安装。
2. 不确定是否安装时先运行 `--version` 或 `Get-Command`，不要直接安装。
3. 全局安装的工具（如 `cargo-expand`）记录版本，避免团队环境差异。
4. `tauri dev` 已包含前端与 Rust 的监听，`cargo-watch` 不是必需。
5. 不在项目根目录堆积工具配置文件；按工具约定放置。
