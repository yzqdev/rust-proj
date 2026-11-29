---
name: tauri-ipc
description: Tauri 2 前后端 IPC 通信：invoke、事件 emit/listen/once、Channel 流式进度、窗口定向通信、Rust/TypeScript 类型映射与错误传递。当需要设计前后端接口、推送后端事件、反馈长任务进度或排查 IPC 收不到数据时使用。
---

# 前后端 IPC 通信

## Overview

Tauri 的 IPC 有三条常用通道：

| 通道 | 方向 | 适合 |
|---|---|---|
| Command（`invoke`） | 前端 → Rust → 前端 | 请求/响应，一次调用一个结果 |
| Event（`emit` / `listen`） | Rust → 前端，或前端 → Rust | 广播、状态变更通知、解耦 |
| Channel（`Channel<T>`） | Rust → 前端（绑定一次调用） | 长任务进度、流式数据 |

选择原则：**需要返回值用 Command；需要通知用 Event；需要一次调用持续推进度用 Channel**。

## Command

```rust
#[tauri::command]
async fn load_profile(user_id: String) -> Result<ProfileDto, String> {
    todo!()
}
```

```ts
import { invoke } from "@tauri-apps/api/core";

const profile = await invoke<ProfileDto>("load_profile", { userId: "u-1" });
```

要点：

- 前端参数是 camelCase：`user_id` → `userId`。
- 前端只能拿到 `Result` 的成功值；`Err` 会 reject Promise。
- 命令必须在 `generate_handler!` 注册。

## Event

Rust 发往前端：

```rust
use tauri::{AppHandle, Emitter};

#[derive(Clone, serde::Serialize)]
struct DownloadProgress {
    id: String,
    percent: f32,
}

app.emit("download-progress", DownloadProgress { id: "1".into(), percent: 42.0 })?;
// 或定向发送
app.emit_to("main", "download-progress", payload)?;
```

前端监听：

```ts
import { listen, once } from "@tauri-apps/api/event";

const unlisten = await listen<DownloadProgress>("download-progress", (event) => {
  console.log(event.payload.percent);
});

// 只监听一次
await once<DownloadProgress>("download-progress", (event) => {
  console.log("first", event.payload);
});

// 组件卸载时
unlisten();
```

前端发往后端（需要 `emit` / `emit_to` 权限）：

```ts
import { emit } from "@tauri-apps/api/event";
await emit("frontend-ready", { window: "main" });
```

```rust
use tauri::Listener;

app.listen("frontend-ready", |event| {
    tracing::info!(payload = event.payload(), "frontend ready");
});
```

事件特点：

- 广播式：`emit` 发给所有 webview，`emit_to` 定向。
- 不保证前端已就绪；窗口刚创建时可能错过早期事件。需要可靠送达时用命令拉取初始状态。
- 事件没有返回值，失败不会回到 Rust。

## Channel

Rust 端：

```rust
use serde::Serialize;
use tauri::ipc::Channel;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase", tag = "event", content = "data")]
enum TaskEvent {
    Progress { percent: f32, message: String },
    Done { output: String },
}

#[tauri::command]
async fn run_task(on_event: Channel<TaskEvent>) -> Result<(), String> {
    for i in 0..=100 {
        on_event
            .send(TaskEvent::Progress {
                percent: i as f32,
                message: format!("step {i}"),
            })
            .map_err(|e| e.to_string())?;
    }
    on_event
        .send(TaskEvent::Done { output: "ok".into() })
        .map_err(|e| e.to_string())?;
    Ok(())
}
```

前端：

```ts
import { Channel, invoke } from "@tauri-apps/api/core";

const onEvent = new Channel<TaskEvent>();
onEvent.onmessage = (msg) => {
  if (msg.event === "progress") console.log(msg.data.percent);
  if (msg.event === "done") console.log(msg.data.output);
};

await invoke("run_task", { onEvent });
```

Channel 与 Event 的区别：

- Channel 与某次调用绑定，生命周期随命令结束；不会广播到其他窗口。
- Channel 适合"用户点一次、后端持续报告进度"。
- 任务需要跨页面/跨窗口可见时，用应用级事件或后端状态 + 查询命令。

## 类型映射

| Rust | TypeScript | 注意 |
|---|---|---|
| `String` / `&str` | `string` | |
| `bool` | `boolean` | |
| `i8`~`i32`、`u8`~`u32`、`f32`/`f64` | `number` | |
| `i64` / `u64` | `number` | 超过 `2^53` 会丢精度，ID 用 `String` |
| `Option<T>` | `T \| null` | 可省略或传 `null` |
| `Vec<T>` | `T[]` | |
| `HashMap<String, T>` | `Record<string, T>` | |
| 结构体 | `interface` | 字段默认保持 Rust 命名；建议 `rename_all = "camelCase"` |
| 枚举（默认） | `{ Variant: payload }` | 建议 `tag`/`content` 生成可判别联合 |
| `Result<T, E>` | `Promise<T>` | `E` 必须 `Serialize` |
| `Vec<u8>` | `number[]` | 大二进制不要这样传，用文件或 raw response |

建议的前端类型：

```ts
export interface ProfileDto {
  id: string;
  displayName: string;
  updatedAt: number;
}
```

类型可以由 Rust 手写维护，也可以引入 `specta` / `tauri-specta` 之类的第三方工具自动生成（非官方，需评估维护状态）。

## 错误传递

```rust
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("invalid input: {0}")]
    Invalid(String),
}

impl serde::Serialize for AppError {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}
```

```ts
try {
  await invoke("load_profile", { userId });
} catch (error) {
  // error 是 Err 序列化后的值，不一定是 Error 实例
  console.error(error);
}
```

需要前端按错误码分支时，返回结构化错误 `{ code, message }`，不要解析字符串。

## 性能与设计

- 单次 IPC 有 JSON 序列化成本；列表接口分页，避免一次传几十 MB。
- 高频进度事件要节流（例如每 50ms 或每 1%），不要每个字节 emit。
- 大二进制（图片、文件）走文件路径或 `tauri::ipc::Response` 原始字节，不要塞进 JSON 数组。
- 接口按业务域聚合，避免几十个细碎命令。
- 多窗口共享状态以 Rust 为准，前端通过命令读取、通过事件同步。

## References

- 完整示例（8 个场景）、事件 vs Channel 决策、类型映射细节：`references/ipc-patterns.md`
- Command 与状态：`../tauri-command/SKILL.md`
- 权限：`../tauri-security/SKILL.md`
- 排查：`../../docs/troubleshooting.md`
