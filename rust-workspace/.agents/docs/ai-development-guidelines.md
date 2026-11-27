# Rust AI Agent 开发行为规范

本规范约束 AI Agent 在本工作区及 Rust 项目中的工作方式。它面向“如何安全、准确地修改 Rust 代码”，与具体语言知识分离。

## 修改前

1. 检查现有目录结构、`Cargo.toml`、`Cargo.lock`、`rust-toolchain.toml` 与项目文档。
2. 确认项目使用的 Edition、Rust 版本、Runtime（如 tokio）与已有依赖。
3. 优先理解现有架构，不无理由推翻已有设计。
4. 查看 `.agents/memory/known-issues.md`，避免重复踩坑。

## 编码原则

1. 不随意升级依赖版本或更改 Rust Edition；确有需要时说明原因并等待确认。
2. 优先使用 Rust Stable 与成熟 Crate；Nightly 功能单独标注。
3. 优先使用标准库解决问题，避免不必要第三方依赖。
4. 新增依赖前检查现有依赖是否已具备相同能力。
5. 合理使用所有权、借用和生命周期，避免用大量 `Clone` 绕过设计问题。
6. 不为绕过借用检查器引入 `unsafe`；Unsafe/FFI/指针/内存管理代码需要额外审查。
7. 异步项目明确 Runtime，避免混用不兼容运行时；不在 async 中做阻塞操作。
8. 生产代码避免对外部输入使用 `unwrap`/`expect`，返回 `Result` 并补充上下文。
9. 库代码使用稳定错误类型（如 `thiserror`），应用代码可用 `anyhow` 聚合。

## 验证与交付

1. 修改后先 `cargo check` 快速反馈。
2. 按项目流程执行 `cargo fmt`、`cargo clippy`、`cargo test`。
3. 只记录实际执行过的验证；无法验证的功能明确说明，不声称测试通过。
4. 对无法运行 GUI、桌面应用、长期服务的情况，不自动启动。
5. 交付前将工作摘要追加到 `.agents/memory/worklog.md`。

## 安全边界

1. 不执行 `git reset --hard`、强制推送或可能破坏现有工作的操作。
2. 未经确认不修改全局 Rust 工具链配置。
3. 不删除或覆盖用户未提交的文件；危险操作先说明并等待授权。
4. 中间产物按 `.agents/docs/artifact_guide.md` 集中管理。
5. Windows 环境优先给出 `pwsh` 命令，同时兼顾 Linux/macOS。

## 输出要求

- 说明修改了哪些文件、为什么修改、验证结果如何。
- 涉及 API 签名或行为变化时，给出调用方迁移说明。
- 不确定的 API 或版本信息标注“待核实”，用官方文档核对。
- 代码示例标注文件名与所属模块，提供必要 `Cargo.toml` 依赖。
