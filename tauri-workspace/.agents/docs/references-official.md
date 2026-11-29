# 官方资料与版本基线

本文件记录本工作区依据的技术版本与官方资料入口。知识库中的 API、配置字段与命令以这里列出的官方文档为准；当实际项目锁定的版本与本基线不同时，以项目 `Cargo.toml`、`package.json`、`Cargo.lock`、`pnpm-lock.yaml` 为准。

## 一、版本基线（实测日期 2026-11-27）

| 技术 | 基线版本 | 来源 |
|---|---|---|
| Tauri（Rust crate `tauri`） | 2.12.7 | crates.io API 查询 |
| Tauri CLI（npm `@tauri-apps/cli`） | 2.12.6 | npm registry 查询 |
| Rust | 1.100.0 stable（x86_64-pc-windows-msvc） | 本机 `rustc --version` |
| Cargo | 1.100.0 | 本机 `cargo --version` |
| Node.js | 26.13.0 | 本机 `node -v` |
| pnpm | 12.18.0 | 本机 `pnpm -v` |
| Tailwind CSS | 4.3.5 | npm registry 查询 |
| Vite | 8.3.8 | npm registry 查询 |
| WebView2 Runtime | 158.0.4370.45 | 本机注册表查询 |
| Visual Studio | Professional 2026（18.10.1），含 MSVC | 本机 vswhere 查询 |

补充说明：

- Tauri 2 的主版本从 2.0 起稳定，2.x 的小版本会持续增加命令、配置与插件能力。写文档时应标注"2.x 可用"，涉及较新的字段时注明所需最低小版本，无法确认时标注"待核实"。
- Vue 3、React 的 npm registry 查询结果存在缓存不一致，本工作区不锁定其小版本；以项目实际安装结果为准（可用 `pnpm view vue version`、`pnpm view react version` 现场确认）。
- 本机未全局安装 Tauri CLI，也没有 `~/.cargo/config.toml`。优先使用项目内的 `pnpm tauri`，不要假设 `cargo tauri` 可用。
- 本机未安装 Docker，不要生成依赖 Docker 的构建或测试流程。

## 二、Tauri 官方资料

| 资料 | 地址 | 用途 |
|---|---|---|
| Tauri 2 文档 | https://v2.tauri.app/ | 概念、指南、配置、插件、发布 |
| Tauri 配置参考 | https://v2.tauri.app/reference/config/ | `tauri.conf.json` 字段与默认值 |
| Tauri JS API | https://v2.tauri.app/reference/javascript/api/ | 前端 API（`@tauri-apps/api`） |
| Tauri Rust API | https://docs.rs/tauri/latest/tauri/ | `tauri` crate API |
| Tauri 官方仓库 | https://github.com/tauri-apps/tauri | 源码、示例、issue |
| 官方插件仓库 | https://github.com/tauri-apps/plugins-workspace | 官方插件源码与文档 |
| 官方插件文档 | https://v2.tauri.app/plugin/ | 各官方插件使用说明 |
| 安全与 ACL | https://v2.tauri.app/security/ | Capabilities、Permissions、Scopes |
| 发布与分发 | https://v2.tauri.app/distribute/ | 打包、签名、更新 |
| 官方示例 | https://github.com/tauri-apps/tauri/tree/dev/examples | 可运行示例 |

## 三、Rust 官方资料

| 资料 | 地址 |
|---|---|
| Rust 官方文档 | https://doc.rust-lang.org/ |
| The Rust Book | https://doc.rust-lang.org/book/ |
| Cargo 手册 | https://doc.rust-lang.org/cargo/ |
| docs.rs（crate API） | https://docs.rs/ |
| Rust 异步编程 | https://rust-lang.github.io/async-book/ |
| Tokio 文档 | https://tokio.rs/ |
| Serde 文档 | https://serde.rs/ |
| SQLx 文档 | https://docs.rs/sqlx/ |
| rusqlite 文档 | https://docs.rs/rusqlite/ |

## 四、前端官方资料

| 资料 | 地址 |
|---|---|
| Vue 3 文档 | https://vuejs.org/ |
| Vue Router | https://router.vuejs.org/ |
| Pinia | https://pinia.vuejs.org/ |
| React 文档 | https://react.dev/ |
| React Router | https://reactrouter.com/ |
| Zustand | https://zustand.docs.pmnd.rs/ |
| TypeScript 文档 | https://www.typescriptlang.org/docs/ |
| Vite 文档 | https://vite.dev/ |
| pnpm 文档 | https://pnpm.io/ |
| Tailwind CSS 文档 | https://tailwindcss.com/docs |
| Element Plus 文档 | https://element-plus.org/ |
| Vitest 文档 | https://vitest.dev/ |
| Vue Test Utils | https://test-utils.vuejs.org/ |
| React Testing Library | https://testing-library.com/docs/react-testing-library/intro/ |

## 五、Windows / 跨平台资料

| 资料 | 地址 |
|---|---|
| WebView2 文档 | https://learn.microsoft.com/microsoft-edge/webview2/ |
| windows-rs | https://github.com/microsoft/windows-rs |
| winreg | https://docs.rs/winreg/ |
| MSIX / NSIS / WiX | https://v2.tauri.app/distribute/windows-installer/ |
| macOS 签名与公证 | https://v2.tauri.app/distribute/sign/macos/ |
| Linux 分发 | https://v2.tauri.app/distribute/ |

## 六、引用原则

1. 优先引用官方文档与官方仓库，其次是 docs.rs、MDN 等权威资料；不以博客文章作为主要依据。
2. 引用时记录适用版本，例如"Tauri 2.x"、"Tailwind CSS 4.x"、"Vite 8.x"。
3. 对无法从官方资料确认的行为，写成"待核实"并说明验证方式，不编造 API、配置字段或插件功能。
4. 同一事实只保留一个权威来源：版本基线在本文件，命令细节在 `command-cheatsheet.md`，配置字段在 `config-reference.md`，插件清单在 `plugins-catalog.md`。
