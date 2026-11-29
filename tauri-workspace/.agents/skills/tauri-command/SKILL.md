---
name: tauri-command
description: Tauri 2 Rust 命令、状态管理与异步后端开发。当需要编写 #[tauri::command]、处理命令参数/返回值、设计错误类型、使用 State/Mutex/RwLock、运行后台任务、避免阻塞主线程时使用。
---

# Rust 命令与后端开发

## Overview

Command 是前端进入 Rust 的唯一常规入口。好的命令像 HTTP Controller：只做参数接收、调用业务服务、把结果或错误转换成可序列化形式。业务逻辑放在 service / repository 层，命令本身保持轻薄，否则项目很快会变成"所有逻辑塞在 lib.rs"。

## 基本形态

```rust
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}
```

注册：

```rust
tauri::Builder::default()
    .invoke_handler(tauri::generate_handler![greet, save_note])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
```

前端：

```ts
import { invoke } from "@tauri-apps/api/core";

const message = await invoke<string>("greet", { name: "Tauri" });
```

要点：

- 命令函数名是前端调用的名字；重命名会影响前端。
- 前端参数默认使用 camelCase：Rust `file_path` → 前端 `filePath`。
- 参数少于 1 个时可以省略第二参数；有参数时应传对象。
- 返回值必须实现 `serde::Serialize`，参数必须实现 `serde::Deserialize`。

## 参数与返回值

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateNoteInput {
    title: String,
    content: String,
    tags: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct NoteDto {
    id: String,
    title: String,
    updated_at: i64,
}

#[tauri::command]
async fn create_note(input: CreateNoteInput) -> Result<NoteDto, String> {
    // 调用 service，而不是在这里写数据库细节
    todo!()
}
```

类型映射的完整说明见 `tauri-ipc` Skill；这里只需记住：**简单用 `&str`/`String`/数字，复杂用结构体 + serde 属性**。

## 异步命令

```rust
#[tauri::command]
async fn fetch_remote(url: String) -> Result<String, String> {
    let resp = reqwest::get(&url).await.map_err(|e| e.to_string())?;
    resp.text().await.map_err(|e| e.to_string())
}
```

规则：

- `async fn` 命令在 Tauri 的异步运行时执行，适合网络、异步数据库。
- 同步命令默认在主线程执行；耗时同步操作要改成异步命令 + `spawn_blocking`。
- 不要在 `.await` 期间持有 `std::sync::MutexGuard`。需要跨 await 的锁用 `tokio::sync::Mutex`。
- CPU 密集任务用 `tauri::async_runtime::spawn_blocking`，不要占用异步 worker。

## 错误处理

命令错误返回 `Result<T, E>`，`E` 必须可序列化。最短路径是 `Result<T, String>`，但业务项目更适合定义错误类型：

```rust
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("I/O 错误: {0}")]
    Io(#[from] std::io::Error),
    #[error("数据库错误: {0}")]
    Db(#[from] sqlx::Error),
    #[error("参数非法: {0}")]
    Invalid(String),
}

impl serde::Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

#[tauri::command]
async fn read_config(path: String) -> Result<String, AppError> {
    let content = tokio::fs::read_to_string(&path).await?;
    Ok(content)
}
```

不要直接把 `anyhow::Error` 作为命令错误：它不实现 `Serialize`。可以在 service 内部用 `anyhow` 组织上下文，在命令边界转换为 `AppError`。

## 状态管理

```rust
use std::sync::{Arc, Mutex};

pub struct AppState {
    pub db: sqlx::SqlitePool,
    pub counter: Mutex<u64>,
}

#[tauri::command]
fn increment(state: tauri::State<'_, AppState>) -> u64 {
    let mut counter = state.counter.lock().expect("counter poisoned");
    *counter += 1;
    *counter
}

pub fn run() {
    let state = AppState {
        db: todo!(),
        counter: Mutex::new(0),
    };

    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![increment])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

选择：

| 场景 | 建议 |
|---|---|
| 只读配置、连接池 | 直接放 `State`，用 `Arc` 共享 |
| 少量可变状态、同步命令 | `std::sync::Mutex` |
| 读多写少 | `std::sync::RwLock` |
| 异步命令中需要持锁跨 await | `tokio::sync::Mutex` / `RwLock` |
| 大量并发读写 | 重新评估数据结构（`dashmap`、消息队列） |

避免把整个应用状态塞进一个全局 `Mutex<AppState>`，这会让所有命令串行化。

## 命令组织

推荐：

```text
src-tauri/src/
├── lib.rs              # Builder、插件、命令注册
├── commands/
│   ├── mod.rs
│   ├── notes.rs
│   └── settings.rs
├── services/           # 业务逻辑
├── repositories/       # 数据访问
├── models/             # DTO、实体
├── error.rs
└── state.rs
```

```rust
// lib.rs
mod commands;
mod services;
mod repositories;
mod state;

.invoke_handler(tauri::generate_handler![
    commands::notes::list_notes,
    commands::notes::create_note,
    commands::settings::get_settings,
])
```

原则：

- 命令函数只做参数转换与 service 调用，不写 SQL。
- 多个命令共享的逻辑放 service，而不是互相调用命令。
- 命令返回值使用 DTO，不直接暴露数据库实体。
- 命令按业务域分模块，不要按技术类型分成"所有 getter.rs"。

## 参考

- 状态、并发、错误、后台任务的详细模式：`references/state-async-errors.md`
- 前后端类型映射与事件/Channel：`../tauri-ipc/SKILL.md`
- 分层与模块组织：`../tauri-architecture/SKILL.md`
- Rust 异步与 Tokio 基础：`F:\rust-proj\rust-workspace\.agents\docs\async-fundamentals.md`、`F:\rust-proj\rust-workspace\.agents\docs\tokio.md`
