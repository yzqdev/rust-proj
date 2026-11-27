---
name: rust-performance
description: Rust 性能分析与优化指南，用于定位热点、减少分配、改善并发与调整编译 profile。
---

# Rust 性能优化

## Overview

Rust 性能优化应先测量再改动。多数收益来自减少分配、改善数据布局、降低锁竞争和选择合适的并发模型，而不是盲目使用 Unsafe。本 Skill 指导如何建立基线、选择工具和验证优化效果。

## 适用场景

- 服务延迟或吞吐不达标。
- 内存占用或分配次数过高。
- 异步任务调度或锁竞争成为瓶颈。
- 发布构建优化配置。

## 知识依据

- [性能分析](../../docs/performance-profiling.md)、[性能优化](../../docs/performance-optimization.md)
- [并发编程](../../docs/concurrency.md)、[Tokio](../../docs/tokio.md)
- [Unsafe 与底层优化](../../docs/unsafe-low-level.md)、[Cargo 与 Workspace](../../docs/cargo-workspace.md)

## 工作方式

1. 建立基线与指标：延迟分位数、吞吐、分配次数、CPU/内存占用。
2. 用 profiler 定位热点：flamegraph、samply、perf、criterion、dhat 等。
3. 按热点类型选择优化：
   - 分配过多：复用 buffer、`Vec::with_capacity`、`Cow`、`SmallVec`、`bytes`。
   - 数据布局：减少指针追逐，使用连续数组、SoA、合适集合。
   - 并发瓶颈：减少锁粒度、用 `dashmap`/消息传递、限制任务数。
   - 异步开销：减少小任务、批量处理、用 `spawn_blocking` 隔离阻塞。
   - 编译配置：`opt-level=3`、`lto="thin"`、`codegen-units=1`、PGO。
4. 每次只改一个因素，重新测量并保留有效改动。
5. 若使用 Unsafe/SIMD，记录不变量并补充 Miri/Sanitizer 验证。

## 优化原则

- 优先算法与数据结构，其次微优化。
- 零拷贝要权衡生命周期复杂度与所有权清晰度。
- `clone()` 是否昂贵取决于类型；先用 profiler 确认。
- 发布构建与开发构建性能差异大，基准测试用 `--release`。
- 编译器自动内联与单态化通常足够，显式 `#[inline]` 只在有证据时使用。

## 验证

```powershell
cargo build --release
cargo test --release
cargo criterion
```

对优化结果给出前后数据、测试环境、命令与注意事项；数据不稳定时说明噪声来源。

## 输出与安全

不要为了性能擅自引入 Unsafe 或改变公开 API；涉及底层优化时说明安全边界与验证方式。
