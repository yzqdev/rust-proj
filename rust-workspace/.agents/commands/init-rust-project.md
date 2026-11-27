# 初始化 Rust 项目

按当前目录状态初始化 Rust 项目或 Workspace。

## 任务

1. 检查当前目录：是否已有 `Cargo.toml`、`Cargo.lock`、`src/`、`.git`；已有文件时不要覆盖，先说明现状。
2. 读取 `.agents/docs/environment.md`，确认 Rust 版本与目标平台；读取 `.agents/docs/toolchain.md`、`.agents/docs/cargo-workspace.md`。
3. 判断项目类型：bin、lib、Workspace、现有项目补充骨架。
4. 用 `cargo new` / `cargo init` 建立最小骨架；按 [rust-project-init](../skills/rust-project-init/SKILL.md) 组织模块与依赖。
5. 按需添加 `rust-toolchain.toml`、`.gitignore`、README、`tests/`、`benches/`、CI 配置。
6. 运行 `cargo check` 验证；列出后续待办。

## 参考

- [rust-project-init](../skills/rust-project-init/SKILL.md)
- [工程实践](../docs/engineering-practices.md)
- [架构设计](../docs/architecture.md)

## 输出

说明新建/修改的文件、Edition 与 Rust 版本、验证结果与遗留问题。
