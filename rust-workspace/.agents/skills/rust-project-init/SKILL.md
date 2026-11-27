---
name: rust-project-init
description: Rust 项目初始化与工程结构设计指南，用于新建 crate、Workspace 和调整项目骨架时参考。
---

# Rust 项目初始化

## Overview

Rust 项目的初始结构决定后续依赖管理、分层和测试方式。本 Skill 面向从零创建 bin/lib crate、搭建多 crate Workspace，以及为已有项目补充工具链约束的场景。它解释常见结构背后的取舍，而不是规定唯一模板。

## 适用场景

- 新建 CLI、服务、库或 Workspace。
- 为项目固定 Rust 工具链与 Edition。
- 为已有项目补充 CI、测试与文档骨架。

## 知识依据

- [工具链](../../docs/toolchain.md)：rustup、rust-toolchain.toml、Edition。
- [Cargo 与 Workspace](../../docs/cargo-workspace.md)：Cargo.toml、features、resolver、workspace.dependencies。
- [架构设计](../../docs/architecture.md)：单 crate / 多 crate、分层。
- [工程实践](../../docs/engineering-practices.md)：目录组织、配置、版本策略。
- [官方资料索引](../../docs/references-official.md)：核对官方文档。

## 工程结构的形成方式

单 Crate 适合 CLI、小型服务与库：`src/main.rs` 作为入口，`src/lib.rs` 暴露公开 API，业务模块按职责拆分。库项目通常让二进制入口尽量薄，把可测试逻辑放进 lib。

多 Crate Workspace 适合边界清晰的大型系统：根 `Cargo.toml` 用 `[workspace]` 管理成员，`[workspace.dependencies]` 集中版本，`resolver = "3"` 配合 Rust 2024。成员按领域或部署边界拆分，依赖方向保持单向，避免循环。

工具链通过 `rust-toolchain.toml` 固定，使团队与 CI 使用同一 Rust 版本。本机基线为 Rust 1.99.1 stable（x86_64-pc-windows-msvc）；不要在未确认的情况下修改用户指定版本。

## 工作方式

1. 确认目标：二进制、库、Workspace 或现有项目升级；确认 Edition 与最低 Rust 版本。
2. 用 `cargo new` / `cargo init` 建立最小骨架，再按职责添加模块。
3. 在 `Cargo.toml` 写明 name、version、edition、rust-version、license；依赖按用途分组。
4. 按需添加 `rust-toolchain.toml`、`.gitignore`、README、`tests/`、`.github/workflows/ci.yml`。
5. 用 `cargo check` 验证骨架；逐步补齐测试与文档。

## 约定

- 默认使用稳定版 Rust 与当前稳定 Edition；Nightly 特性单独标注。
- 依赖先核对已有能力再新增；版本与 features 集中管理。
- 公开 API 通过 `lib.rs` 暴露；内部模块用 `pub(crate)` 控制可见性。
- 配置用强类型结构，在启动时校验；敏感信息来自环境变量或 secrets。

## 常见问题

| 现象 | 处理方式 |
|---|---|
| 成员 crate 互相引用 | 提取公共 crate 或调整分层，避免循环依赖 |
| 依赖版本不一致 | 使用 `[workspace.dependencies]` 与 `cargo tree -d` 排查 |
| 工具链与预期不符 | `rustup show` 检查 `RUSTUP_TOOLCHAIN`、toolchain 文件与 override |
| CI 缺少组件 | 在 CI 安装 rustfmt/clippy 并缓存构建目录 |

## 输出与安全

交付时列出新建/修改的文件、目录用途、使用的 Edition 与 Rust 版本、验证命令及结果。未经确认不修改全局工具链，不覆盖已有 `Cargo.toml` 的用户配置。Windows 环境给出 `pwsh` 命令，并兼顾 Linux/macOS。
