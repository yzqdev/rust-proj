---
name: rust-refactor
description: Rust 代码重构指南，用于改善类型设计、模块边界、错误处理与异步结构时参考。
---

# Rust 重构

## Overview

Rust 重构通常围绕三件事展开：让类型更精确、让边界更清晰、让错误处理更一致。由于借用检查器的存在，重构应小步进行，每步用 `cargo check` 与测试保护。

## 适用场景

- 降低重复代码与复杂度。
- 拆分巨型模块或调整 crate 边界。
- 把 panic 风格改为 Result 风格。
- 从同步代码迁移到异步，或反向简化。

## 知识依据

- [所有权与内存](../../docs/ownership-and-memory.md)、[高级类型与 Trait](../../docs/advanced-types.md)
- [错误处理](../../docs/error-handling.md)、[架构设计](../../docs/architecture.md)
- [Cargo 与 Workspace](../../docs/cargo-workspace.md)、[测试](../../docs/testing.md)

## 常见重构方向

### 类型与不变量

- 用 newtype 表达身份与单位：`struct UserId(Uuid)`、`struct Port(u16)`。
- 用枚举替代多个 `bool` 的非法组合。
- 把“无效状态不可表达”作为设计目标，校验集中在构造函数。
- 用 `Cow<'a, str>` 减少不必要的分配；用 `Arc<T>` 表达共享只读。

### 模块与依赖边界

- 领域逻辑不依赖框架类型；通过 trait 抽象外部服务。
- 大模块按职责拆分；公开 API 收束到 `lib.rs` 或 `mod.rs`。
- 多 crate 拆分时保持依赖单向，避免把公共类型塞进上层 crate。

### 错误处理

- 库代码把 `panic!`/`unwrap` 改为返回 `Result`。
- 定义错误枚举或 `thiserror` 类型，保留 `source`。
- 应用入口统一添加上下文与转换为用户可读响应。

### 异步迁移

- 明确 Runtime，优先贯穿式异步而不是同步/异步混用。
- 把阻塞 IO 与 CPU 密集任务放进 `spawn_blocking` 或 rayon。
- 用消息传递替代复杂共享状态，避免持锁跨 `.await`。

## 工作方式

1. 建立测试基线：运行现有测试，记录失败项。
2. 选择最小重构单元，先改类型或接口，再改实现。
3. 每步执行 `cargo check`；编译通过后运行测试。
4. 检查公开 API 变化，必要时更新文档与示例。
5. 对行为变化增加测试，避免只重构结构却改变语义。

## 注意事项

- 不为消除借用检查错误而随意 `Clone` 或 `unsafe`。
- 不改变用户指定的 Edition 与依赖版本；升级依赖单独讨论。
- 大范围文件移动前确认 Git 状态，避免覆盖用户修改。

## 输出

说明重构目标、前后结构、API 变化、验证结果和遗留风险。
