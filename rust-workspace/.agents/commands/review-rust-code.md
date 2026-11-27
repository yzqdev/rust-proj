# Rust 代码审查

对当前改动做 Rust 专项审查。

## 任务

1. 检查 `git status`、`git diff`、`git diff --cached`，确定审查范围；不执行破坏性 Git 操作。
2. 读取 [rust-code-review](../skills/rust-code-review/SKILL.md)，按所有权、错误处理、并发/异步、Unsafe、测试与 API 设计维度检查。
3. 对 Unsafe/FFI 改动追加 [rust-unsafe-review](../skills/rust-unsafe-review/SKILL.md) 检查。
4. 运行适用的检查：`cargo check`、`cargo fmt --check`、`cargo clippy`、`cargo test`；记录真实结果。
5. 按“阻塞问题 / 改进建议 / 验证结果”输出。

## 参考

- [rust-code-review](../skills/rust-code-review/SKILL.md)
- [代码质量](../docs/code-quality.md)
- [AI 开发规范](../docs/ai-development-guidelines.md)
