# Rust 调试

诊断 Rust 编译错误、panic 或运行时异常。

## 任务

1. 记录完整错误信息与复现步骤；用 `cargo check` 快速定位编译期问题。
2. 按 [rust-debug](../skills/rust-debug/SKILL.md) 判断错误类别：所有权/生命周期、trait bound、类型不匹配、panic、并发/异步。
3. 必要时使用 `RUST_BACKTRACE=1`、测试 `--nocapture`、clippy、cargo expand。
4. 若为异步问题，读 [rust-async](../skills/rust-async/SKILL.md) 与 [Tokio](../docs/tokio.md)；若为 Unsafe/FFI，读 [rust-unsafe-review](../skills/rust-unsafe-review/SKILL.md)。
5. 修复后重新运行复现路径与相关测试，输出根因与验证结果。

## 参考

- [rust-debug](../skills/rust-debug/SKILL.md)
- [错误处理](../docs/error-handling.md)
- [代码质量与调试](../docs/code-quality.md)
