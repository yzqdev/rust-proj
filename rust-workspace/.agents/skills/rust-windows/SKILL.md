---
name: rust-windows
description: Windows 平台 Rust 系统编程指南，用于 windows-rs、Win32 API、注册表、服务与平台差异处理。
---

# Windows Rust 系统编程

## Overview

Rust 在 Windows 上既能使用标准库完成跨平台任务，也能通过 `windows`/`windows-sys` crate 调用 Win32/COM API。本 Skill 聚焦平台相关能力的设计方式与安全边界，详细示例见 [Windows 开发](../../docs/windows-development.md)。

## 适用场景

- 调用 Win32 API、访问注册表、管理 Windows 服务。
- 开发 Windows CLI/后台程序、命名管道、DLL 交互。
- 处理 Windows 与 Linux/macOS 的平台差异。

## 知识依据

- [Windows 开发](../../docs/windows-development.md)、[系统编程](../../docs/systems-programming.md)
- [FFI](../../docs/ffi.md)、[Unsafe 与底层优化](../../docs/unsafe-low-level.md)
- [跨平台开发](../../docs/cross-platform.md)、[工具链](../../docs/toolchain.md)

## 工作方式

1. 优先用标准库：文件、路径、进程、环境变量尽量用 `std`，保持跨平台。
2. 需要平台 API 时选择绑定：`windows` 提供高级安全封装，`windows-sys` 是低层原始绑定。
3. 用 `#[cfg(target_os = "windows")]` 隔离平台代码；非 Windows 分支提供明确行为。
4. 对 Win32 句柄、结构体布局、字符串转换与错误码封装安全 Rust API；unsafe 限制在薄封装层。
5. 验证：在 `x86_64-pc-windows-msvc` 目标下 `cargo check`/`cargo test`；必要时用管理员权限测试服务/注册表场景。

## 设计要点

- Windows 路径用 `std::path`；涉及长路径、宽字符时用 `OsString`/`windows` 的 `HSTRING`/`PCWSTR`。
- 句柄需要正确关闭；用 RAII 封装 `HANDLE`，实现 `Drop`。
- 注册表操作明确根键与权限；写入前确认影响范围。
- Windows 服务与守护进程涉及生命周期、信号（SCM 控制码）和错误报告，调试成本高。
- COM 初始化与套间模型需在调用相关 API 前处理。

## 常见问题

| 现象 | 原因 | 处理 |
|---|---|---|
| 链接失败 | 目标/链接器不匹配 | 使用 MSVC target 与对应工具链 |
| 字符串参数错误 | ANSI/UTF-16 混用 | 用 `OsStrExt::encode_wide` 或 windows crate 类型 |
| 句柄泄漏 | 未实现 Drop | 封装 RAII 类型 |
| 权限不足 | 注册表/服务需管理员 | 明确权限要求，避免静默失败 |
| 平台代码污染 | cfg 边界不清 | 按模块隔离平台实现 |

## 输出与安全

说明使用的 Windows crate、API 边界、unsafe 封装、cfg 划分与验证环境。修改系统配置、注册表、服务属于高风险操作，执行前需向用户说明并获得授权。
