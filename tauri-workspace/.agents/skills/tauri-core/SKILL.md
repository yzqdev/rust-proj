---
name: tauri-core
description: Tauri 2 核心架构、运行流程、生命周期与 Tauri 1→2 差异。当需要理解 Tauri 应用如何启动、Rust 与 WebView 如何协作、wry/tao 的职责、或判断某写法是 Tauri 1 还是 Tauri 2 时使用。
---

# Tauri 2 核心架构

## Overview

Tauri 应用由两个世界组成：Rust 进程负责系统能力、窗口、文件、数据库与业务逻辑；WebView 负责界面。两者通过 IPC 通信，而不是让前端直接接触操作系统。理解这条边界，是判断"某段逻辑该放哪"的基础。

Tauri 不是把 Chromium 打包进应用，而是使用系统自带 WebView：Windows 用 WebView2，macOS 用 WKWebView，Linux 用 WebKitGTK。这带来更小的安装包和更低的内存占用，也带来 WebView 版本与行为差异。

## Architecture

```text
┌──────────────────────────────────────────────┐
│ Rust 主进程（应用进程）                        │
│  ├─ tauri（核心：配置、命令、事件、ACL、插件） │
│  ├─ tauri-runtime（运行时抽象）                │
│  ├─ tauri-runtime-wry（wry + tao 实现）        │
│  └─ 你的业务代码 / 插件 / 数据库 / 系统调用     │
│                    │ IPC                       │
│  ┌─────────────────▼────────────────────────┐ │
│  │ WebView（系统组件）                        │ │
│  │  Vue / React / 原生 JS + CSS              │ │
│  └───────────────────────────────────────────┘ │
└──────────────────────────────────────────────┘
```

职责划分：

- `tauri`：应用 Builder、命令注册、事件、窗口 API、权限校验、插件系统、路径解析。
- `wry`：跨平台 WebView 封装（WebView2 / WKWebView / WebKitGTK）。
- `tao`：跨平台窗口与事件循环（窗口、菜单、托盘、显示器、事件循环）。
- `tauri-runtime` / `tauri-runtime-wry`：把 tauri 的抽象接到具体窗口与 WebView 实现。

实践含义：

- 窗口、菜单、托盘等能力最终由 `tao` 提供，平台差异会体现在这些 API 的行为上。
- WebView 的差异（CSS 支持、字体、媒体、拖放）来自系统组件，不是 Tauri 能完全抹平的。
- IPC 是唯一的常规通道；前端不能直接调用 Rust 函数，必须通过命令或事件。

## 启动与生命周期

典型入口（Tauri 2 模板）：

```rust
// src-tauri/src/main.rs
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    app_lib::run();
}
```

```rust
// src-tauri/src/lib.rs
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // 应用初始化：创建窗口、注册托盘、初始化数据库
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}
```

关键阶段：

1. `tauri::generate_context!()` 读取 `tauri.conf.json`、图标、capabilities，编译期嵌入资源。
2. `Builder` 注册插件、命令、`setup` 回调、窗口事件处理。
3. `run()` 创建事件循环；`setup` 在事件循环开始前执行，适合初始化状态与窗口。
4. 窗口创建并加载 `devUrl`（开发）或 `frontendDist`（生产）。
5. 前端就绪后通过 `invoke` 调用命令。
6. 退出时触发 `RunEvent::ExitRequested` / `Exit`；窗口关闭默认不退出应用（可配置）。

生命周期事件（Rust）：

```rust
app.run(|app_handle, event| match event {
    tauri::RunEvent::Ready => { /* 事件循环就绪 */ }
    tauri::RunEvent::ExitRequested { api, .. } => { /* 可 api.prevent_exit() */ }
    tauri::RunEvent::Exit => { /* 清理资源 */ }
    _ => {}
});
```

窗口事件通过 `on_window_event` 或 `WebviewWindow::on_window_event` 处理，常见有 `CloseRequested`、`Resized`、`Moved`、`Focused`。

## WebView 与系统组件

| 平台 | WebView | 运行时依赖 |
|---|---|---|
| Windows | WebView2（Chromium） | WebView2 Runtime，Win10/11 常预装 |
| macOS | WKWebView | 系统自带 |
| Linux | WebKitGTK | 需要安装 webkit2gtk 等系统包 |

影响：

- Windows 上 WebView2 版本由运行时决定，旧版本可能缺少新 CSS/JS 特性。
- macOS 的 WKWebView 与 Safari 行为接近，某些 Chromium 特有 API 不存在。
- Linux 的 WebKitGTK 版本与发行版相关，媒体编解码可能受系统 codec 影响。
- 调试方式不同：Windows 可用 WebView2 远程调试，macOS 可用 Safari 开发菜单，Linux 可用 WebKit Inspector（按环境）。

## Tauri 1 与 Tauri 2 的主要区别

| 主题 | Tauri 1 | Tauri 2 |
|---|---|---|
| 前端调用 | `invoke` 来自 `@tauri-apps/api/tauri` | `invoke` 来自 `@tauri-apps/api/core` |
| 权限 | allowlist | ACL：capabilities + permissions + scopes |
| 插件 | 核心内置较多能力 | 能力迁移到官方插件，按需安装 |
| 移动端 | 不支持 | 支持 Android/iOS |
| 配置 | `tauri.conf.json` 的 `tauri` / `allowlist` 段 | `app` / `bundle` / `plugins` 段，独立 capabilities 文件 |
| 打开 URL/文件 | `shell.open` | `tauri-plugin-opener` |
| 事件 API | `@tauri-apps/api/event` | 同名，但窗口/应用广播区分更明确 |
| 通道 | 无统一 Channel | `tauri::ipc::Channel<T>` 支持流式进度 |

判断旧资料是否适用：看到 `allowlist`、`@tauri-apps/api/tauri`、`shell.open`、`window.__TAURI__.tauri` 时，基本可判定为 Tauri 1 写法，不要直接套用。

## Project Structure

```text
project/
├── src/                    # 前端源码
├── src-tauri/
│   ├── Cargo.toml
│   ├── build.rs
│   ├── tauri.conf.json
│   ├── capabilities/
│   │   └── default.json
│   ├── icons/
│   └── src/
│       ├── main.rs
│       └── lib.rs
├── package.json
└── vite.config.ts
```

## Design

Tauri 的设计取向是"前端负责界面，Rust 负责能力"：

- 需要文件、数据库、系统 API、长时间任务 → Rust 后端。
- 纯展示、表单、路由、动画 → 前端。
- 需要跨窗口共享的状态 → Rust 端持有事实，前端通过命令/事件同步。
- 需要权限控制的能力 → 必须经过 ACL，而不是前端自己判断。

## References

- 详细运行流程、线程模型与生命周期代码：`references/architecture-and-lifecycle.md`
- 版本与官方资料：`../../docs/references-official.md`
- 配置字段：`../../docs/config-reference.md`
- 与 Rust 工作区的知识分工：`../../docs/rust-reuse.md`
