# Skills

本索引列出工作区内 Rust 专用 AI Skills。Skill 是面向具体开发场景的指南，回答“这类任务在 Rust 中通常如何理解与组织”，详细技术资料在 [.agents/docs/](../docs/) 与 [README.md](../../README.md)。

| Skill | 用途 | 典型触发 |
|---|---|---|
| [rust-project-init](rust-project-init/SKILL.md) | 项目初始化与工程结构设计 | 新建 crate / Workspace、调整骨架 |
| [rust-code-review](rust-code-review/SKILL.md) | Rust 代码审查 | PR 审查、质量评估 |
| [rust-refactor](rust-refactor/SKILL.md) | 代码重构 | 拆分模块、类型设计改进、错误处理改造 |
| [rust-debug](rust-debug/SKILL.md) | 错误诊断与调试 | 编译错误、panic、借用失败、任务卡住 |
| [rust-async](rust-async/SKILL.md) | 异步 Rust 开发 | Future/Tokio、任务与背压设计 |
| [rust-performance](rust-performance/SKILL.md) | 性能分析与优化 | 延迟/吞吐/分配问题、profile 调整 |
| [rust-unsafe-review](rust-unsafe-review/SKILL.md) | Unsafe Rust 安全审查 | 裸指针、FFI、内存布局、UB 风险 |
| [rust-ffi](rust-ffi/SKILL.md) | FFI 与跨语言互操作 | C ABI、bindgen、pyo3/napi-rs 等 |
| [rust-wasm](rust-wasm/SKILL.md) | WASM 开发 | wasm-bindgen、浏览器/WASI 应用 |
| [rust-web](rust-web/SKILL.md) | Web 后端开发 | Axum 服务、路由、认证、中间件 |
| [rust-windows](rust-windows/SKILL.md) | Windows 系统编程 | windows-rs、Win32、注册表/服务 |
| [rust-testing](rust-testing/SKILL.md) | 测试与质量保障 | 单测/集成测试、mock、属性测试 |
| [rust-dependency-audit](rust-dependency-audit/SKILL.md) | 依赖分析与安全审计 | 新增依赖、版本冲突、漏洞/许可证 |
| [rust-documentation](rust-documentation/SKILL.md) | 文档编写 | rustdoc、文档测试、README/CHANGELOG |

## 使用建议

- 一个任务常需要组合多个 Skill：`rust-web` 通常配合 `rust-async`、`rust-testing`、`rust-dependency-audit`。
- 遇到 Unsafe/FFI 代码时，先读 `rust-unsafe-review` 或 `rust-ffi`，再做修改。
- Skill 中的链接指向 `.agents/docs/` 详细资料；不要把所有技术细节复制进 Skill。
- 本索引只维护 Skill 列表与用途，不复制 Skill 正文。
