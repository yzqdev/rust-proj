---
name: rust-async
description: 异步 Rust 开发指南，用于 Future 模型、Tokio Runtime、任务调度与并发边界设计。
---

# 异步 Rust 开发

## Overview

异步 Rust 的核心是把 IO 等待转换为可挂起的 Future，由 Runtime 在少量线程上调度大量任务。正确使用该模型需要理解 `Future`/`Pin`/`Waker`、Runtime 边界、Send 约束与同步阻塞的影响。

## 适用场景

- 设计异步服务、并发任务与通道。
- 排查 Future 未执行、任务卡住、非 Send Future 问题。
- 在同步与异步代码之间建立边界。

## 知识依据

- [异步基础](../../docs/async-fundamentals.md)、[Tokio](../../docs/tokio.md)、[并发编程](../../docs/concurrency.md)
- [错误处理](../../docs/error-handling.md)、[Web 框架](../../docs/web-frameworks.md)
- [性能分析](../../docs/performance-profiling.md)

## 工作方式

1. 明确 Runtime：项目使用 Tokio 还是其他运行时；确认 features 与 Runtime flavor。
2. 设计任务边界：哪些是 IO 并发，哪些是 CPU 密集，哪些需要阻塞调用。
3. 选择同步原语：异步场景优先 `tokio::sync`；阻塞工作用 `spawn_blocking` 或 rayon。
4. 处理取消与超时：用 `select!`、`timeout`、`CancellationToken`；确保取消时资源正确清理。
5. 验证：`cargo check`、异步测试（`#[tokio::test]`）、必要时用 tokio-console 观察任务。

## 设计要点

- `async fn` 是懒性的：只有被 `.await` 或被 Runtime 调度时才执行。
- `tokio::spawn` 要求 `Future: Send + 'static`；捕获数据通常用 `async move`。
- 避免在 async 中持有 `std::sync::Mutex` 跨 `.await`；优先缩短临界区或用 `tokio::sync::Mutex`。
- 通道容量提供背压；无界通道会掩盖过载问题。
- `join!`/`try_join!` 用于同一任务内并发等待；`spawn` 用于独立任务。
- `async trait` 静态分发用原生 async fn；需要 `dyn Trait` 时用 `async-trait`。

## 常见问题

| 现象 | 可能原因 | 处理 |
|---|---|---|
| Future 没执行 | 没 `.await` 或没有 Runtime | 加 await，使用 `#[tokio::main]` |
| `future is not Send` | 捕获 Rc/RefCell 或跨 await 持非 Send | 改 Arc<Mutex<_>> 或 spawn_local |
| 线程全部卡住 | 在 async 中阻塞 | `spawn_blocking`、异步库 |
| 任务泄漏 | 未管理 JoinHandle | 用 JoinSet 或取消令牌 |
| 混用运行时报错 | 多个 async runtime 共存 | 统一 Runtime |

## 输出与安全

交付时说明 Runtime 选择、任务模型、同步/异步边界、取消与背压策略、测试结果。对未观察过的运行时行为标注“未验证”，不凭推测下结论。
