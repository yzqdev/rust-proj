# IPC 完整示例与类型映射

以下示例均按 Tauri 2 写法，假设命令已注册在 `generate_handler!` 中。

## 示例 1：前端调用 Rust Command

```rust
// src-tauri/src/commands/greet.rs
#[tauri::command]
pub fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}
```

```rust
// src-tauri/src/lib.rs
.invoke_handler(tauri::generate_handler![commands::greet::greet])
```

```ts
// src/api/greet.ts
import { invoke } from "@tauri-apps/api/core";

export function greet(name: string): Promise<string> {
  return invoke<string>("greet", { name });
}
```

## 示例 2：Command 接收复杂对象

```rust
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateOrderInput {
    pub customer_id: String,
    pub items: Vec<OrderItem>,
    pub remark: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderItem {
    pub sku: String,
    pub quantity: u32,
    pub price_cents: i64,
}

#[tauri::command]
pub fn create_order(input: CreateOrderInput) -> Result<String, String> {
    if input.items.is_empty() {
        return Err("订单至少包含一个商品".into());
    }
    Ok("order-1".into())
}
```

```ts
export interface OrderItem {
  sku: string;
  quantity: number;
  priceCents: number;
}

export interface CreateOrderInput {
  customerId: string;
  items: OrderItem[];
  remark?: string | null;
}

await invoke<string>("create_order", {
  input: {
    customerId: "c-1",
    items: [{ sku: "A-1", quantity: 2, priceCents: 1999 }],
    remark: null,
  },
});
```

注意：

- 结构体字段用了 `rename_all = "camelCase"`，前端必须传 `customerId`，不是 `customer_id`。
- 没有 `rename_all` 时前端要按 Rust 的 snake_case 字段名传。
- `Option<T>` 可以省略，也可以显式传 `null`。

## 示例 3：返回结构化数据

```rust
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderDto {
    pub id: String,
    pub status: OrderStatus,
    pub total_cents: i64,
    pub created_at: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    Pending,
    Paid,
    Shipped,
}

#[tauri::command]
pub fn get_order(id: String) -> Result<OrderDto, String> {
    Ok(OrderDto {
        id,
        status: OrderStatus::Paid,
        total_cents: 4999,
        created_at: 1_760_000_000_000,
    })
}
```

```ts
export type OrderStatus = "pending" | "paid" | "shipped";

export interface OrderDto {
  id: string;
  status: OrderStatus;
  totalCents: number;
  createdAt: number;
}
```

带数据的枚举建议使用内部标签，前端更容易写可判别联合：

```rust
#[derive(Serialize)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
pub enum TaskResult {
    Ok { value: String },
    Failed { reason: String },
}
```

```ts
type TaskResult =
  | { type: "ok"; data: { value: string } }
  | { type: "failed"; data: { reason: string } };
```

## 示例 4：Rust 主动通知前端

```rust
use tauri::{AppHandle, Emitter};
use serde::Serialize;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncState {
    pub syncing: bool,
    pub pending: usize,
}

pub fn notify_sync(app: &AppHandle, syncing: bool, pending: usize) -> tauri::Result<()> {
    app.emit("sync-state", SyncState { syncing, pending })
}
```

在命令、后台任务、窗口事件中都可以调用 `emit`。`emit` 来自 `tauri::Emitter` trait，需要 `use tauri::Emitter;`。

## 示例 5：前端监听后端事件

```ts
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { onMounted, onUnmounted, ref } from "vue";

interface SyncState {
  syncing: boolean;
  pending: number;
}

const state = ref<SyncState>({ syncing: false, pending: 0 });
let unlisten: UnlistenFn | undefined;

onMounted(async () => {
  unlisten = await listen<SyncState>("sync-state", (event) => {
    state.value = event.payload;
  });
});

onUnmounted(() => {
  unlisten?.();
});
```

React：

```tsx
useEffect(() => {
  let unlisten: UnlistenFn | undefined;
  listen<SyncState>("sync-state", (event) => setState(event.payload)).then((fn) => {
    unlisten = fn;
  });
  return () => unlisten?.();
}, []);
```

注意：

- `listen` 是异步的，组件可能先卸载；用标志位或可选链避免泄漏。
- 只监听一次用 `once`。
- 事件名建议集中定义常量，避免前后端拼写不一致。

## 示例 6：长任务通过 Channel 反馈进度

```rust
use serde::Serialize;
use tauri::ipc::Channel;

#[derive(Clone, Serialize)]
#[serde(tag = "event", content = "data", rename_all = "camelCase")]
pub enum ExportEvent {
    Progress { current: usize, total: usize, percent: f32 },
    Finished { path: String },
}

#[tauri::command]
pub async fn export_report(
    rows: usize,
    on_event: Channel<ExportEvent>,
) -> Result<(), String> {
    for current in 1..=rows {
        // 模拟工作
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        if current % 10 == 0 || current == rows {
            let percent = current as f32 / rows as f32 * 100.0;
            on_event
                .send(ExportEvent::Progress { current, total: rows, percent })
                .map_err(|e| e.to_string())?;
        }
    }
    on_event
        .send(ExportEvent::Finished { path: "C:/exports/report.csv".into() })
        .map_err(|e| e.to_string())?;
    Ok(())
}
```

```ts
import { Channel, invoke } from "@tauri-apps/api/core";

type ExportEvent =
  | { event: "progress"; data: { current: number; total: number; percent: number } }
  | { event: "finished"; data: { path: string } };

export async function exportReport(rows: number, onProgress: (percent: number) => void) {
  const onEvent = new Channel<ExportEvent>();
  onEvent.onmessage = (msg) => {
    if (msg.event === "progress") onProgress(msg.data.percent);
    if (msg.event === "finished") console.log(msg.data.path);
  };
  await invoke("export_report", { rows, onEvent });
}
```

Channel 与 Event 的选择：

```text
只需要一次最终结果           → Command
需要持续进度，且只属于本次调用 → Channel
需要通知所有窗口/页面         → Event
需要可靠送达且前端可能较晚加载 → Command 拉取 + Event 增量
```

## 示例 7：前后端共享业务状态

Rust 持有事实，前端只做镜像：

```rust
use std::sync::RwLock;
use serde::Serialize;

#[derive(Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AppSnapshot {
    pub unread: usize,
    pub current_project: Option<String>,
}

pub struct AppState {
    pub snapshot: RwLock<AppSnapshot>,
}

#[tauri::command]
pub fn get_snapshot(state: tauri::State<'_, AppState>) -> AppSnapshot {
    state.snapshot.read().expect("lock poisoned").clone()
}

#[tauri::command]
pub fn set_current_project(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    project: String,
) -> Result<(), String> {
    use tauri::Emitter;
    {
        let mut snapshot = state.snapshot.write().map_err(|e| e.to_string())?;
        snapshot.current_project = Some(project);
    }
    let snapshot = state.snapshot.read().map_err(|e| e.to_string())?.clone();
    app.emit("snapshot-changed", snapshot).map_err(|e| e.to_string())
}
```

前端启动时先 `get_snapshot`，之后监听 `snapshot-changed`。这样窗口重建、多窗口打开都能拿到一致状态。

## 示例 8：IPC 错误处理与类型定义

```rust
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("文件不存在: {0}")]
    NotFound(String),
    #[error("没有权限: {0}")]
    Forbidden(String),
    #[error("数据库错误: {0}")]
    Db(#[from] sqlx::Error),
}

impl serde::Serialize for AppError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}
```

需要结构化错误时：

```rust
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorPayload {
    pub code: &'static str,
    pub message: String,
}

impl From<AppError> for ErrorPayload {
    fn from(value: AppError) -> Self {
        match value {
            AppError::NotFound(message) => Self { code: "not_found", message },
            AppError::Forbidden(message) => Self { code: "forbidden", message },
            AppError::Db(err) => Self { code: "db", message: err.to_string() },
        }
    }
}
```

```ts
export type CommandError = { code: string; message: string };

export async function safeInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(cmd, args);
  } catch (error) {
    if (typeof error === "object" && error && "code" in error) {
      throw new Error((error as CommandError).message);
    }
    throw new Error(String(error));
  }
}
```

## 九、多窗口定向通信

```rust
app.emit_to("settings", "theme-changed", "dark")?;
```

```ts
import { emitTo } from "@tauri-apps/api/event";
await emitTo("settings", "theme-changed", "dark");
```

要求目标窗口 label 存在；窗口关闭后发送会失败或无人接收。

## 十、IPC 调试清单

1. 命令名与 Rust 函数名一致？是否已注册？
2. 参数是 camelCase 吗？结构体字段是否 `rename_all`？
3. 事件名大小写一致？监听是否在 emit 之前建立？
4. 错误是否可序列化？前端 catch 到的是什么类型？
5. 多窗口是否发错 label？
6. 权限是否覆盖当前窗口？
7. 大 payload 是否导致卡顿或序列化失败？
