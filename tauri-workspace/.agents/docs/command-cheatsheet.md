# 命令速查（Tauri 2 + PowerShell 7）

本文件只整理常用命令的**用途、执行目录与参数**。命令以 Tauri 2.x 与当前本机环境为准（见 `environment.md`）。Tauri CLI 版本变化可能增加参数，不确定时用 `pnpm tauri <command> --help` 现场确认。

## 一、环境准备

| 目的 | 命令 | 执行目录 |
|---|---|---|
| 查看 Rust 版本 | `rustc --version` | 任意 |
| 查看 Cargo 版本 | `cargo --version` | 任意 |
| 查看 Node | `node -v` | 任意 |
| 查看 pnpm | `pnpm -v` | 任意 |
| 安装 MSVC 生成工具 | 通过 Visual Studio Installer 勾选"使用 C++ 的桌面开发" | 不适用 |
| 安装 WebView2 | Windows 10/11 通常已预装；缺失时安装 Evergreen Runtime | 不适用 |
| 安装 Tauri CLI（全局，可选） | `cargo install tauri-cli --version "^2" --locked` | 任意 |
| 安装 Tauri CLI（项目内，推荐） | `pnpm add -D @tauri-apps/cli@latest` | 前端项目根 |
| 查看 Tauri 环境诊断 | `pnpm tauri info` | 含 `src-tauri` 的项目根 |

本机当前状态：Tauri CLI 未全局安装，`cargo tauri` 不可用；项目内使用 `pnpm tauri`。Rust target 仅安装了 `x86_64-pc-windows-msvc` 与 `wasm32-unknown-unknown`。

## 二、创建与初始化项目

| 目的 | 命令 | 说明 |
|---|---|---|
| 新建 Tauri 项目 | `pnpm create tauri-app` | 交互式选择前端框架与包管理器；也可写 `pnpm create tauri-app@latest` |
| 在现有前端项目加入 Tauri | `pnpm add -D @tauri-apps/cli@latest` 然后 `pnpm tauri init` | `init` 会询问前端开发地址、构建产物目录、before 命令 |
| 手动安装前端 API 包 | `pnpm add @tauri-apps/api` | 前端调用 `invoke`、事件、窗口 API 时需要 |
| 初始化移动端工程（可选） | `pnpm tauri android init` / `pnpm tauri ios init` | 需要额外的 Android SDK / Xcode 环境；本机未验证移动端流程 |
| 生成图标 | `pnpm tauri icon .\app-icon.png` | 输入 1024×1024 PNG，生成 `src-tauri/icons/` 全套图标 |

`pnpm tauri init` 的典型回答（Vite + Vue/React 项目）：

- Frontend dev server URL：`http://localhost:1420`（或项目实际端口）
- Frontend dist directory：`../dist`
- Frontend dev command：`pnpm dev`
- Frontend build command：`pnpm build`

## 三、日常开发

| 目的 | 命令 | 执行目录 |
|---|---|---|
| 启动开发模式 | `pnpm tauri dev` | 项目根 |
| 仅启动前端开发服务器 | `pnpm dev` | 项目根 |
| 检查 Rust 编译 | `cargo check` | `src-tauri` |
| 构建 Debug | `cargo build` | `src-tauri` |
| 构建 Release | `cargo build --release` | `src-tauri` |
| 运行 Rust 测试 | `cargo test` | `src-tauri` |
| 运行 Clippy | `cargo clippy --all-targets -- -D warnings` | `src-tauri` |
| 检查格式 | `cargo fmt --all -- --check` | `src-tauri` |
| 应用格式 | `cargo fmt --all` | `src-tauri` |
| 前端类型检查 | `pnpm typecheck`（脚本名以 `package.json` 为准） | 项目根 |
| 前端单元测试 | `pnpm test` / `pnpm vitest run` | 项目根 |

说明：

- `pnpm tauri dev` 会按 `beforeDevCommand` 启动前端开发服务器，再编译并运行 Rust 端；不需要同时手动运行 `pnpm dev`。
- 只改前端代码时，Vite HMR 会即时生效；只改 Rust 代码时，Tauri CLI 会重新编译并重启应用。
- `cargo` 命令必须在 `src-tauri` 目录执行，或使用 `cargo --manifest-path src-tauri/Cargo.toml`。

## 四、构建与打包

| 目的 | 命令 | 说明 |
|---|---|---|
| 生产构建 + 打包 | `pnpm tauri build` | 执行 `beforeBuildCommand`，编译 Release 并生成安装包 |
| 仅编译不打包 | `pnpm tauri build --no-bundle` | 用于快速验证 Release 编译 |
| Debug 构建 | `pnpm tauri build --debug` | 保留调试信息，便于排查 Release 专属问题 |
| 指定安装包格式 | `pnpm tauri build --bundles nsis` | Windows 可选 `nsis`、`msi`；也可逗号分隔 |
| 指定目标平台 | `pnpm tauri build --target x86_64-pc-windows-msvc` | 需要对应 target 已安装 |
| 清理前端依赖 | `pnpm install --force` | 仅在依赖异常时使用，不作为日常命令 |
| 清理 Rust 产物 | `cargo clean` | 在 `src-tauri` 执行；会删除整个 target 目录，耗时较长 |

构建产物位置：

- Windows 安装包：`src-tauri/target/release/bundle/nsis/`、`src-tauri/target/release/bundle/msi/`
- 可执行文件：`src-tauri/target/release/<productName>.exe`
- 前端构建产物：`dist/`（由 `frontendDist` 指定）

## 五、插件命令

| 目的 | 命令 | 说明 |
|---|---|---|
| 添加插件 | `pnpm tauri add <plugin-name>` | 例如 `pnpm tauri add fs`、`pnpm tauri add sql`；会添加 Cargo/npm 依赖并更新初始化代码与默认权限（以实际 CLI 行为为准） |
| 查看插件列表 | 参考 `.agents/docs/plugins-catalog.md` | 只列官方与常用插件，不虚构名称 |
| 手动安装插件 | `cargo add tauri-plugin-<name> --manifest-path src-tauri/Cargo.toml` + `pnpm add @tauri-apps/plugin-<name>` | `tauri add` 不适用时使用 |

`tauri add` 之后应检查：

1. `src-tauri/src/lib.rs` 是否已加入 `plugin(...)` 初始化。
2. `src-tauri/capabilities/default.json` 是否已加入对应权限标识符。
3. `src-tauri/Cargo.toml` 与 `package.json` 是否都增加了依赖。

## 六、日志与调试

| 目的 | 命令 / 环境变量 | 说明 |
|---|---|---|
| 查看 Rust 日志 | `$env:RUST_LOG="debug"; pnpm tauri dev` | 配合 `tracing-subscriber` 或 `tauri-plugin-log` |
| 打开 WebView2 远程调试 | `$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS="--remote-debugging-port=9222"; pnpm tauri dev` | 用浏览器访问 `http://localhost:9222` 调试前端；参数名以后续 WebView2 文档为准 |
| 查看详细构建日志 | `$env:RUST_LOG="tauri=debug"; pnpm tauri build` | 排查打包/权限问题时使用 |
| 显示 Tauri 环境信息 | `pnpm tauri info` | 提交 issue 或排查环境问题时优先提供 |

## 七、签名与更新

| 目的 | 命令 | 说明 |
|---|---|---|
| 生成更新签名密钥 | `pnpm tauri signer generate -w $env:USERPROFILE\.tauri\myapp.key` | 生成公钥/私钥；私钥不得提交到仓库 |
| 指定更新私钥构建 | `$env:TAURI_SIGNING_PRIVATE_KEY = Get-Content $env:USERPROFILE\.tauri\myapp.key -Raw; pnpm tauri build` | 用于生成更新签名产物 |
| 带密码的私钥 | 额外设置 `$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | 与生成密钥时设置的密码一致 |
| Windows 代码签名 | 在 `tauri.conf.json` 的 `bundle.windows` 配置证书，或使用自定义 `signCommand` | 具体字段以官方文档与 CLI 版本为准 |

## 八、命令选择原则

1. **项目内优先 `pnpm tauri`**：版本跟随项目依赖，避免全局 CLI 与 `tauri` crate 版本不一致。
2. **Rust 层用 `cargo`**：`cargo check/test/clippy/fmt` 在 `src-tauri` 下执行，反馈最快。
3. **不要在项目根直接跑 `cargo`**：根目录没有 `Cargo.toml`，会报找不到清单文件。
4. **不要假设全局命令存在**：本机 `cargo tauri` 不可用；文档中的 `tauri` 前缀统一写成 `pnpm tauri`。
5. **PowerShell 7 写法**：设置环境变量用 `$env:NAME="value"`，不要用 `set NAME=value` 或 `export`。
