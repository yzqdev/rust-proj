# Rust AI 开发工作区

本工作区面向 Rust 项目的学习、开发、调试、重构、测试、性能优化和跨平台交付。它不是基础语法教程，而是一套供 AI Agent 与开发者共同使用的技术知识库：覆盖 Rust 语言与标准库、Cargo 生态、异步与并发、Web/系统/FFI/WASM、测试与性能、工程化架构，以及面向具体场景的 AI Skills。

工作区版本：**知识库 v1.0.0**（生成日期：2026-11-27；对应 Rust 1.99.1 stable / Rust 2024 Edition）。工作区 AI 规则版本见 [AGENTS.md](AGENTS.md) 首行。

## 快速定位

| 需求 | 入口 |
|---|---|
| AI Agent 进入项目后的规则与目录总览 | [AGENTS.md](AGENTS.md) |
| 语言基础、所有权、错误处理、高级类型 | [语言基础](.agents/docs/language-basics.md)、[所有权与内存](.agents/docs/ownership-and-memory.md)、[错误处理](.agents/docs/error-handling.md)、[高级类型与 Trait](.agents/docs/advanced-types.md) |
| rustup / Cargo / Workspace | [工具链](.agents/docs/toolchain.md)、[Cargo 与 Workspace](.agents/docs/cargo-workspace.md) |
| 标准库与常用 Crate | [标准库](.agents/docs/standard-library.md)、[Crate 索引](.agents/docs/crates-index.md) |
| 异步、Tokio、并发 | [异步基础](.agents/docs/async-fundamentals.md)、[Tokio](.agents/docs/tokio.md)、[并发编程](.agents/docs/concurrency.md) |
| Web 后端 | [Web 框架](.agents/docs/web-frameworks.md)、[Web 基础](.agents/docs/web-fundamentals.md)、[Web 工程实践](.agents/docs/web-engineering.md) |
| 系统编程、Windows、FFI、WASM | [系统编程](.agents/docs/systems-programming.md)、[Windows 开发](.agents/docs/windows-development.md)、[FFI](.agents/docs/ffi.md)、[WASM](.agents/docs/wasm.md) |
| 测试、调试、质量、性能 | [测试](.agents/docs/testing.md)、[代码质量](.agents/docs/code-quality.md)、[性能分析](.agents/docs/performance-profiling.md)、[性能优化](.agents/docs/performance-optimization.md) |
| 工程架构与开发规范 | [架构设计](.agents/docs/architecture.md)、[工程实践](.agents/docs/engineering-practices.md)、[AI 开发规范](.agents/docs/ai-development-guidelines.md) |
| 命令与 Crate 速查 | [命令速查](.agents/docs/command-cheatsheet.md)、[Crate 速查](.agents/docs/crate-cheatsheet.md) |
| 参考资料与示例规范 | [官方资料索引](.agents/docs/references-official.md)、[代码示例规范](.agents/docs/code-examples-guidelines.md) |
| AI Skills 索引 | [Skills INDEX](.agents/skills/INDEX.md) |
| 版本与维护记录 | [版本记录](VERSION.md)、[工作日志](.agents/memory/worklog.md)、[已知坑](.agents/memory/known-issues.md) |

## 使用方式

1. AI Agent 处理 Rust 任务时先读 `AGENTS.md`，再按任务类型读取对应 Skill（`.agents/skills/`）与 Docs（`.agents/docs/`）。
2. 修改代码前先检查 `Cargo.toml`、`Cargo.lock`、`rust-toolchain.toml` 和现有目录结构；优先复用已有依赖与 Edition。
3. 快速检查用 `cargo check`，交付前按项目已有流程执行 `cargo fmt`、`cargo clippy`、`cargo test`。
4. 本知识库中的示例默认面向 Rust 1.99.1 stable + Rust 2024 Edition；Nightly API 会单独标注。

## 文档维护约定

- 技术主题文档按主题拆分，避免单文件超过 1000 行；超过时优先按子主题拆分。
- 同一知识点只保留一个权威来源；其他文档通过相对链接引用。
- 第三方库版本与 API 以 `docs.rs` 和项目官方文档为准；无法核实的 API 标注“待核实”，不得编造。
- 新增/修改/删除文件、重要决策和验证结果追加到 [工作日志](.agents/memory/worklog.md)；踩坑沉淀到 [已知坑](.agents/memory/known-issues.md)。
