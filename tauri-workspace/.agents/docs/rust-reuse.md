# 与 Rust AI 工作区的知识复用

## 一、两个工作区的关系

本工作区（`F:\rust-proj\tauri-workspace`）专注 Tauri 桌面应用开发；Rust 通用知识由 `F:\rust-proj\rust-workspace` 维护。两者保持独立，通过引用互补，不复制同一份内容。

| 主题 | 归属 | 说明 |
|---|---|---|
| 所有权、借用、生命周期 | Rust 工作区 | Tauri 文档只讲这些规则在命令参数、状态与异步任务中的实际影响 |
| Trait、泛型、错误处理基础 | Rust 工作区 | 本工作区补充 Tauri 特有的错误序列化与命令错误返回 |
| Cargo、Workspace、依赖管理 | Rust 工作区 | 本工作区只讲 `src-tauri/Cargo.toml` 与前端工程共存时的注意事项 |
| 异步、Tokio、并发 | Rust 工作区 | 本工作区重点讲 Tauri 运行时、异步命令、`State` 并发访问 |
| 测试、Clippy、格式化 | Rust 工作区 | 本工作区补充 Tauri 命令与 IPC 的测试方式 |
| Tauri 架构、IPC、ACL、窗口、插件、打包 | 本工作区 | Rust 工作区不覆盖 |
| Windows API 调用 | 两边都有 | Rust 工作区讲 `windows-rs` 通用用法；本工作区讲在 Tauri 进程/窗口模型中的集成方式 |

## 二、Rust 工作区实际结构

已核对（2026-11-27）的目录与文件如下。

```text
F:\rust-proj\rust-workspace\
├── AGENTS.md
├── README.md
├── PROJECT.md
├── VERSION.md
└── .agents\
    ├── docs\          # 通用 Rust 知识
    ├── skills\        # rust-async、rust-debug、rust-testing 等
    ├── commands\
    └── memory\
```

### 可直接复用的 docs

| 主题 | 文件 |
|---|---|
| 语言基础 | `.agents/docs/language-basics.md` |
| 所有权与内存 | `.agents/docs/ownership-and-memory.md` |
| 错误处理 | `.agents/docs/error-handling.md` |
| 高级类型 | `.agents/docs/advanced-types.md` |
| 工具链与 Cargo | `.agents/docs/toolchain.md`、`.agents/docs/cargo-workspace.md` |
| 命令速查 | `.agents/docs/command-cheatsheet.md` |
| 标准库 | `.agents/docs/standard-library.md` |
| 常用 crate | `.agents/docs/crates-index.md`、`.agents/docs/crate-cheatsheet.md` |
| 异步 | `.agents/docs/async-fundamentals.md`、`.agents/docs/tokio.md` |
| 并发 | `.agents/docs/concurrency.md` |
| 数据库 | `.agents/docs/crates-database.md` |
| 序列化 | `.agents/docs/crates-serialization.md` |
| 日志与错误 crate | `.agents/docs/crates-logging-errors.md` |
| 网络与 HTTP | `.agents/docs/crates-network.md`、`.agents/docs/web-crates.md` |
| 配置 | `.agents/docs/crates-config.md` |
| 测试 | `.agents/docs/testing.md` |
| 性能 | `.agents/docs/performance-optimization.md`、`.agents/docs/performance-profiling.md` |
| Windows 开发 | `.agents/docs/windows-development.md` |
| 跨平台 | `.agents/docs/cross-platform.md` |
| 桌面相关 | `.agents/docs/desktop.md` |
| 官方资料索引 | `.agents/docs/references-official.md` |

### 可复用的 skills

`rust-async`、`rust-code-review`、`rust-debug`、`rust-dependency-audit`、`rust-documentation`、`rust-ffi`、`rust-performance`、`rust-project-init`、`rust-refactor`、`rust-testing`、`rust-unsafe-review`、`rust-wasm`、`rust-web`、`rust-windows`。

### 可复用的 commands

`add-rust-dependency.md`、`debug-rust.md`、`init-rust-project.md`、`review-rust-code.md`。

## 三、使用方式

1. 遇到 Rust 语言问题（借用冲突、生命周期、Trait 设计、Cargo 配置）→ 先读 Rust 工作区对应 docs。
2. 遇到 Tauri 集成问题（命令注册、IPC、权限、窗口、打包）→ 读本工作区。
3. 交叉问题（例如"异步命令中的 `Mutex` 如何选型"）→ 先读本工作区对应 Skill 的说明，再回 Rust 工作区查 `concurrency.md` 与 `tokio.md`。
4. 引用时写明路径与主题，例如"通用所有权规则见 `F:\rust-proj\rust-workspace\.agents\docs\ownership-and-memory.md`"。
5. 不复制整个文档；本工作区只保留 Tauri 语境下的差异与结论。
6. 不修改 Rust 工作区，除非用户明确要求并确认影响范围。

## 四、Tauri 语境下的 Rust 补充点

以下内容 Rust 工作区不会专门讲，本工作区在各 Skill 中展开：

- 命令函数的参数与返回值必须满足 `serde` 序列化要求。
- `tauri::State` 要求类型 `Send + Sync + 'static`，共享状态通常配合 `Arc<Mutex<...>>` 或 `tokio::sync::Mutex`。
- 同步命令在主线程执行，耗时逻辑应使用 `async` 命令或 `tauri::async_runtime::spawn_blocking`。
- 错误类型需要实现 `serde::Serialize` 才能作为命令错误返回给前端。
- `AppHandle`、`Window`、`WebviewWindow`、`Channel` 都可作为命令参数由 Tauri 注入。
- 插件初始化发生在 `Builder` 阶段，插件状态与命令注册遵循 `tauri::plugin::Builder` 的约定。
- Windows 专属代码应通过 `#[cfg(target_os = "windows")]` 隔离，避免影响 macOS/Linux 构建。
