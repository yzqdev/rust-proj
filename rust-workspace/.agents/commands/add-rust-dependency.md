# 添加 Rust 依赖

为项目新增或升级第三方 crate。

## 任务

1. 检查现有 `Cargo.toml` 与 `Cargo.lock`，确认是否已有同能力依赖。
2. 按 [rust-dependency-audit](../skills/rust-dependency-audit/SKILL.md) 评估 crate：用途、维护状态、MSRV、features、许可证、传递依赖。
3. 用 `cargo add <crate>` 添加并锁定版本；按需要使用 `default-features = false`。
4. 运行 `cargo check`、`cargo clippy`、`cargo test`；记录结果。
5. 更新文档与工作日志；说明选择理由与风险。

## 参考

- [rust-dependency-audit](../skills/rust-dependency-audit/SKILL.md)
- [Crate 索引](../docs/crates-index.md)
- [Cargo 与 Workspace](../docs/cargo-workspace.md)
