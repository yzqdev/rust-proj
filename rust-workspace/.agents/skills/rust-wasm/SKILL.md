---
name: rust-wasm
description: Rust WebAssembly 开发指南，用于 wasm-bindgen/wasm-pack、浏览器与 WASI 应用开发。
---

# Rust WASM 开发

## Overview

Rust 可通过 `wasm32-unknown-unknown` 编译为浏览器可执行的 WebAssembly，也可通过 WASI 目标运行在非浏览器运行时。本 Skill 覆盖绑定生成、JS 互操作、前端框架与常见的体积/调试问题。

## 适用场景

- 把 Rust 库暴露给 JavaScript 使用。
- 用 Rust 编写前端或 WASI 应用。
- 排查 wasm 编译、体积、内存与 JS 边界问题。

## 知识依据

- [WASM](../../docs/wasm.md)、[跨平台开发](../../docs/cross-platform.md)
- [FFI](../../docs/ffi.md)、[工具链](../../docs/toolchain.md)
- [桌面与前端框架](../../docs/desktop.md)

## 工作方式

1. 确认目标：浏览器（`wasm32-unknown-unknown`）或 WASI（`wasm32-wasip1`）。本机已安装 `wasm32-unknown-unknown`，其他目标先 `rustup target add`。
2. 选择绑定方式：
   - `wasm-bindgen`：Rust↔JS 函数/类型绑定。
   - `js-sys` / `web-sys`：调用 JS 与浏览器 API。
   - `wasm-bindgen-futures`：把 Rust Future 桥接为 JS Promise。
   - `wasm-pack`：构建与打包 npm crate。
3. 设计边界：JS 侧传简单类型或 serde 序列化的数据；大对象尽量留在 wasm 内存中，通过句柄操作。
4. 构建与测试：`wasm-pack build`、`wasm-bindgen-test`；前端项目用 Trunk 等工具。
5. 优化体积：`wee_alloc`（需评估维护状态）、`opt-level = "z"`、`lto`、strip、按需启用 web-sys features。

## 设计要点

- wasm 与 JS 之间的字符串/数组转换有拷贝成本；热路径应减少跨边界调用次数。
- `web-sys` features 按 API 启用，避免打包整个 Web API。
- 浏览器没有文件系统与线程（除 SharedArrayBuffer 场景）；异步 IO 依赖 JS API。
- WASI 应用使用 WASI 目标与运行时，不等同于浏览器 wasm。
- 前端框架（Leptos/Yew/Dioxus）适合 Rust 全栈，但与纯 wasm 库是不同层次的选择。

## 常见坑

| 现象 | 原因 | 修复 |
|---|---|---|
| `can't find crate for core` | 目标未安装 | `rustup target add wasm32-unknown-unknown` |
| JS 调用签名不匹配 | wasm-bindgen 类型映射理解错误 | 核对官方示例与生成代码 |
| 体积过大 | web-sys features 过多、调试信息未剥离 | 精简 features、release 配置 |
| Promise/Future 混用错误 | 未使用 wasm-bindgen-futures | 用 `JsFuture` 或 `wasm_bindgen_futures::spawn_local` |
| 内存增长导致引用失效 | JS 缓存了 wasm 内存偏移 | 不缓存裸偏移，使用封装句柄 |

## 输出与安全

说明目标 triple、绑定方式、JS/Rust 边界设计、构建命令、测试结果与体积优化措施。对未运行过的浏览器/WASI 运行时明确标注。
