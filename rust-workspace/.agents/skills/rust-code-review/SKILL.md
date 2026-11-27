---
name: rust-code-review
description: Rust 代码审查指南，关注所有权、错误处理、并发安全、API 设计与性能陷阱。
---

# Rust 代码审查

## Overview

Rust 审查不只是风格检查，更重要的是验证所有权模型、错误传播、并发边界与 Unsafe 不变量。本 Skill 帮助 AI 从“能否编译”进一步检查“是否安全、是否可维护、是否稳定”。

## 适用场景

- PR/MR 代码审查。
- 接手他人 Rust 代码后的质量评估。
- 修改核心模块前的风险识别。

## 知识依据

- [所有权与内存](../../docs/ownership-and-memory.md)、[高级类型与 Trait](../../docs/advanced-types.md)
- [错误处理](../../docs/error-handling.md)、[异步基础](../../docs/async-fundamentals.md)、[Tokio](../../docs/tokio.md)
- [并发编程](../../docs/concurrency.md)、[Unsafe 与底层优化](../../docs/unsafe-low-level.md)
- [代码质量](../../docs/code-quality.md)、[API Guidelines](../../docs/references-official.md)

## 审查维度

### 1. 所有权与 API 设计

- 参数是否使用了合适的借用形式（`&T`、`&mut T`、拥有值），是否存在不必要的 `.clone()`。
- 返回引用是否有清晰生命周期来源；是否有返回局部变量引用的风险。
- 公开 API 是否遵循 `AsRef`/`Into` 等常规 trait，错误类型是否稳定。
- 枚举是否准确表达状态空间，避免非法组合。

### 2. 错误处理

- 库代码是否对可恢复错误返回 `Result`，而不是 `panic!`。
- 应用代码是否用 `anyhow::Context` 保留上下文，错误信息是否面向用户可读。
- `?` 的错误转换是否正确；是否吞掉根因。
- `unwrap`/`expect` 是否仅用于测试或已证明的不变量。

### 3. 并发与异步

- 异步函数是否被正确 `.await`，是否在 async 中执行阻塞操作。
- 是否持锁跨 `.await`；是否混用 `std::sync::Mutex` 与 Tokio 任务。
- `spawn` 的 Future 是否满足 `Send + 'static`；非 Send 任务是否使用 LocalSet。
- 通道容量、背压、任务取消是否明确。

### 4. Unsafe 与 FFI

- 每个 `unsafe` 块是否有注释说明不变量与安全性理由。
- 裸指针生命周期、对齐、别名规则是否满足 Rust 内存模型。
- FFI 字符串与内存分配/释放是否成对，回调异常是否跨越 ABI 边界。
- 是否可以用安全抽象替代 Unsafe。

### 5. 质量与测试

- 新增逻辑是否有单元测试或集成测试；边界条件是否覆盖。
- 是否运行 `cargo check`、`cargo fmt --check`、`cargo clippy`、`cargo test`。
- 依赖变更是否说明原因，是否引入重复或高风险的 crate。
- 文档与公开 API 示例是否同步更新。

## 工作方式

1. 先看 diff 与相关模块上下文，不孤立判断片段。
2. 按上述维度逐项检查，记录“问题 + 位置 + 影响 + 建议”。
3. 区分阻塞问题与优化建议，避免把风格偏好写成硬性错误。
4. 对 Unsafe、并发、错误处理问题给出更明确的验证要求。

## 输出格式

- 结论：可合并 / 需修改后再审。
- 阻塞问题：文件:行号、问题描述、影响、修复建议。
- 改进建议：可选优化与原因。
- 验证结果：实际运行的命令与结果；未运行项写明原因。

## 安全注意

审查中不要执行破坏性 Git 操作；对无法确定的 API 以官方文档核对，不凭印象下结论。
