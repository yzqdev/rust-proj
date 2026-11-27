---
name: rust-ffi
description: Rust FFI 与跨语言互操作指南，用于 C ABI、绑定生成和内存/异常安全边界设计。
---

# Rust FFI 开发

## Overview

FFI 让 Rust 与 C/C++/Python/Java/C#/Node.js 等语言互操作。核心风险不在语法，而在 ABI 兼容、内存所有权、字符串表示和异常边界。本 Skill 指导如何设计窄而清晰的 FFI 边界。

## 适用场景

- Rust 调用 C/C++ 库或被其他语言调用。
- 生成/维护绑定（bindgen、cbindgen、cxx、pyo3、napi-rs、uniffi）。
- 审查 FFI 函数的内存与异常安全。

## 知识依据

- [FFI 基础](../../docs/ffi.md)、[跨语言互操作](../../docs/ffi-interop.md)
- [Unsafe 与底层优化](../../docs/unsafe-low-level.md)、[Windows 开发](../../docs/windows-development.md)
- [官方资料索引](../../docs/references-official.md)

## 工作方式

1. 明确调用方向与 ABI：Rust→C、C→Rust、C++、Python/Java/Node.js；确定目标平台与调用约定。
2. 设计窄接口：用 `#[repr(C)]` 结构体、标量参数、显式长度和错误码；避免跨边界传递 Rust 独有类型。
3. 明确所有权：谁分配谁释放；字符串用 `CString`/`CStr` 或原始指针 + 长度，提供配套的 free 函数。
4. 封装 unsafe：把不安全操作限制在薄封装层，对外暴露安全 Rust API。
5. 生成绑定：C header → Rust 用 bindgen；Rust → C header 用 cbindgen；C++ 用 cxx/autocxx；多语言用 uniffi。
6. 验证：跨平台编译、单元测试、集成测试；对回调与错误路径重点测试。

## FFI 接口约定

- 导出函数用 `extern "C"`；回调也需明确 ABI。
- 结构体字段使用 C 兼容类型；`bool` 跨语言差异大，使用 `u8` 更安全。
- 错误用返回码 + out 参数，或显式错误结构体；不要让 panic 跨越 FFI 边界。
- 文档写明线程安全、生命周期、空指针行为与释放函数。

## 常见坑

| 现象 | 原因 | 修复 |
|---|---|---|
| 字符串乱码/越界 | UTF-8 与 C 字符串表示不同 | 用 CString/CStr，显式长度 |
| 双重释放 | 两边都释放同一内存 | 明确分配与释放方 |
| panic 跨 FFI 导致 UB | 未捕获 panic | 用 `catch_unwind` 转错误码 |
| 结构体布局不一致 | 对齐/字段顺序差异 | `#[repr(C)]` + 绑定生成 |
| 回调悬垂 | 回调函数指针生命周期不足 | 持久保存并保证存活 |

## 输出与安全

说明 ABI、绑定方式、所有权规则、错误转换、平台与验证结果。对未验证的语言/平台组合明确标注；Unsafe 代码按 `rust-unsafe-review` Skill 审查。
