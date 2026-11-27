---
name: rust-debug
description: Rust 错误诊断与调试指南，用于编译错误、借用检查失败、panic 与运行时问题分析。
---

# Rust 调试与错误诊断

## Overview

Rust 调试分为编译期诊断与运行时诊断。编译期重点是类型、生命周期与 trait 约束；运行时重点是 panic、日志、断点和异步任务状态。本 Skill 提供定位思路与工具选择，不替代具体项目上下文。

## 适用场景

- 编译错误、借用检查器报错、trait bound 不满足。
- 运行时 panic、死锁、任务卡住。
- 第三方 crate API 使用错误。

## 知识依据

- [语言基础](../../docs/language-basics.md)、[所有权与内存](../../docs/ownership-and-memory.md)
- [错误处理](../../docs/error-handling.md)、[代码质量与调试](../../docs/code-quality.md)
- [Tokio](../../docs/tokio.md)、[并发编程](../../docs/concurrency.md)

## 编译期问题

| 错误类别 | 常见原因 | 定位方式 |
|---|---|---|
| `use of moved value` | 非 Copy 值被移动 | 检查调用链中所有权转移点 |
| `cannot borrow as mutable` | 借用冲突 | 缩小作用域，检查同时存在的引用 |
| `borrowed value does not live long enough` | 返回局部引用或生命周期不足 | 明确输出来源，改为拥有值 |
| `trait bound not satisfied` | 泛型缺约束或类型不匹配 | 阅读完整 trait bound 与 impl |
| `type mismatch: usize/u32` | 索引与长度类型混用 | 用 `usize` 或 `TryFrom` |

处理方式：从第一条错误开始修；用 `cargo check` 快速迭代；对复杂生命周期画出变量作用域与引用关系。

## 运行时问题

- `panic!`：设置 `RUST_BACKTRACE=1` 查看调用栈；检查 `unwrap`/`expect`、索引越界、断言。
- 死锁：检查锁顺序、持锁跨 `.await`、嵌套锁；使用日志缩小范围。
- 异步卡住：确认 Future 在 Runtime 内执行；检查是否有阻塞操作占满 worker。
- 内存问题：用 Miri、sanitizer 或 profiler；见 [Unsafe 与底层优化](../../docs/unsafe-low-level.md)。

## 工具选择

```powershell
cargo check                       # 快速编译检查
$env:RUST_BACKTRACE = "1"; cargo run
cargo test -- --nocapture          # 显示测试输出
cargo clippy --all-targets         # 静态分析
cargo expand                       # 展开宏
```

断点调试：VS Code + CodeLLDB、rust-lldb/rust-gdb、IDE 内置调试器。Windows MSVC 环境可用 Visual Studio。

## 工作方式

1. 复现问题并记录完整错误信息。
2. 缩小范围：最小可复现示例或二分修改。
3. 判断阶段：编译期/运行时/异步/平台相关。
4. 查阅本知识库对应文档，核对官方文档 API 签名。
5. 修复后运行 `cargo check`、相关测试和原复现路径。

## 输出

给出根因、修复位置、验证命令与结果。无法复现时说明环境与步骤，不声称已解决。
