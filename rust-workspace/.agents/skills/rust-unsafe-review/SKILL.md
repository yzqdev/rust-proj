---
name: rust-unsafe-review
description: Unsafe Rust 安全审查指南，用于检查裸指针、内存布局、FFI 边界与 UB 风险。
---

# Unsafe Rust 安全审查

## Overview

`unsafe` 不是“关闭借用检查器”，而是把维护内存安全不变量的责任交给开发者。审查 Unsafe 代码的目标是确认每个 unsafe 块都有明确、可验证的安全理由，且外部调用者无法违反这些不变量。

## 适用场景

- 新增或修改 `unsafe fn`、`unsafe impl`、裸指针操作。
- FFI 绑定与跨语言内存边界审查。
- 使用 `MaybeUninit`、`ManuallyDrop`、SIMD、原子操作。

## 知识依据

- [Unsafe 与底层优化](../../docs/unsafe-low-level.md)、[所有权与内存](../../docs/ownership-and-memory.md)
- [FFI](../../docs/ffi.md)、[跨语言互操作](../../docs/ffi-interop.md)
- [性能分析](../../docs/performance-profiling.md)、[代码质量与调试](../../docs/code-quality.md)

## 审查清单

1. **不变量注释**：每个 `unsafe` 块是否写明“为什么安全”，包括指针有效、对齐、初始化、生命周期、别名规则。
2. **别名与可变性**：是否同时存在重叠的 `&mut` 与 `&`；裸指针是否在解引用时仍有效。
3. **初始化**：`MaybeUninit` 是否在使用前完成初始化；未初始化内存是否被当作有效值读取。
4. **所有权与析构**：`ManuallyDrop`、`drop_in_place`、分配/释放是否成对；panic 路径是否泄漏或双重释放。
5. **内存布局**：`#[repr(C)]`/`#[repr(transparent)]` 是否正确；字段顺序、对齐和平台差异是否考虑。
6. **FFI 边界**：C 字符串生命周期、回调异常是否跨 ABI、错误码与所有权转移是否明确。
7. **并发**：`unsafe impl Send/Sync` 的原因是否充分；原子内存顺序是否匹配同步需求。
8. **验证**：是否用 Miri、sanitizer、测试覆盖关键路径；是否在 docs.rs/官方文档核对 API。

## 工作方式

1. 列出所有 unsafe 点及对应不变量。
2. 尝试用安全抽象替代；无法替代时保留最小 unsafe 范围。
3. 用 `SAFETY:` 注释记录理由；为 unsafe API 写 `# Safety` 文档。
4. 运行 Miri / sanitizer（可用时）与相关测试。
5. 对平台相关行为标注验证环境。

## 输出

给出每个 unsafe 点的审查结论、风险等级、修复建议与验证结果。未验证项如实标注；不得把“看起来没问题”写成“已验证安全”。
