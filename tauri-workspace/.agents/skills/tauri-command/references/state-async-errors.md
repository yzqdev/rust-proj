# 状态、并发、错误与后台任务

## 一、State 的生命周期

`.manage(value)` 把值放入 Tauri 的全局状态容器，之后命令通过 `tauri::State<'_, T>` 借用。要求：

- `T: Send + Sync + 'static`
- 同一类型只能 manage 一次；重复 manage 会 panic 或覆盖失败
- 状态在应用启动时创建，在应用退出时释放

```rust
pub struct AppState {
    pub pool: sqlx::SqlitePool,
    pub settings: tokio::sync::RwLock<AppSettings>,
}

pub fn build_state() -> AppState {
    todo!()
}

tauri::Builder::default().manage(build_state());
```

需要从 `AppHandle` 取状态时：

```rust
use tauri::Manager;

let state = app.state::<AppState>();
```

## 二、同步锁与异步锁

### 同步命令

```rust
use std::sync::Mutex;

pub struct Counter(Mutex<u64>);

#[tauri::command]
fn next_id(state: tauri::State<'_, Counter>) -> u64 {
    let mut value = state.0.lock().expect("lock poisoned");
    *value += 1;
    *value
}
```

锁中毒（poison）通常意味着持锁线程 panic。桌面应用可考虑 `parking_lot::Mutex`（不中毒）或显式恢复：

```rust
let mut guard = state.0.lock().unwrap_or_else(|e| e.into_inner());
```

### 异步命令

```rust
use tokio::sync::Mutex;

pub struct JobQueue(pub Mutex<Vec<Job>>);

#[tauri::command]
async fn enqueue(state: tauri::State<'_, JobQueue>, job: Job) -> Result<(), String> {
    let mut queue = state.0.lock().await;
    queue.push(job);
    Ok(())
}
```

**禁止**在 `.await` 期间持有 `std::sync::MutexGuard`：它不是 `Send`，会编译失败；即使强行绕过也会阻塞运行时。

### 读写锁

- 读多写少：`RwLock`。
- 写操作持有时间长、并发写多：重新考虑是否应该用数据库或消息队列，而不是锁。

## 三、命令注入参数

Tauri 会自动注入以下参数，不需要前端传：

| 类型 | 用途 |
|---|---|
| `tauri::AppHandle` | 访问应用级能力、emit 事件、取 state、路径 |
| `tauri::Window` | 当前窗口操作 |
| `tauri::WebviewWindow` | 当前窗口 + WebView |
| `tauri::State<'_, T>` | 全局状态 |
| `tauri::ipc::Channel<T>` | 流式进度 |
| `tauri::ipc::Request` | 原始请求（进阶） |

```rust
use tauri::{AppHandle, Emitter, Manager};

#[tauri::command]
async fn import_file(app: AppHandle, path: String) -> Result<usize, String> {
    let count = do_import(&path).await.map_err(|e| e.to_string())?;
    app.emit("import-finished", count).map_err(|e| e.to_string())?;
    Ok(count)
}
```

`emit` 来自 `tauri::Emitter` trait，使用前需要 `use tauri::Emitter;`。

## 四、后台任务

### 短任务

```rust
#[tauri::command]
async fn scan(dir: String) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        // 同步遍历、CPU 计算
        Ok::<_, std::io::Error>(Vec::new())
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}
```

### 长任务与进度

```rust
use tauri::ipc::Channel;
use serde::Serialize;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase", tag = "event", content = "data")]
enum ImportEvent {
    Started { total: usize },
    Progress { current: usize, percent: f32 },
    Finished { imported: usize },
}

#[tauri::command]
async fn import_all(
    on_event: Channel<ImportEvent>,
    files: Vec<String>,
) -> Result<(), String> {
    let total = files.len();
    on_event.send(ImportEvent::Started { total }).map_err(|e| e.to_string())?;

    for (index, _file) in files.iter().enumerate() {
        // 处理文件
        let percent = (index + 1) as f32 / total as f32 * 100.0;
        on_event
            .send(ImportEvent::Progress { current: index + 1, percent })
            .map_err(|e| e.to_string())?;
    }

    on_event.send(ImportEvent::Finished { imported: total }).map_err(|e| e.to_string())?;
    Ok(())
}
```

前端：

```ts
import { Channel, invoke } from "@tauri-apps/api/core";

const onEvent = new Channel<ImportEvent>();
onEvent.onmessage = (event) => {
  if (event.event === "progress") console.log(event.data.percent);
};

await invoke("import_all", { onEvent, files });
```

Channel 适合"一次调用 + 多次进度"；如果任务需要跨命令持续运行，改用应用级事件或后端任务表。

### 应用级后台任务

```rust
use tauri::{Emitter, Manager};

pub fn start_worker(app: tauri::AppHandle) {
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(10)).await;
            let _ = app.emit("worker-tick", ());
        }
    });
}
```

注意：

- 任务需要退出信号（`CancellationToken`、`AtomicBool` 或 channel），否则应用退出时可能卡住。
- 后台任务里的错误必须记录，不能静默丢弃。
- 不要用 `unwrap` 让整个任务 panic；使用 `tracing::error!` 并决定是否重试。

## 五、错误设计建议

| 层次 | 错误类型 | 说明 |
|---|---|---|
| 命令边界 | `AppError` / `String` | 必须可序列化，给前端可读信息 |
| Service | `thiserror` 枚举 | 表达业务失败（校验、权限、冲突） |
| 基础设施 | `anyhow` / 具体错误 | 附带上下文，向上转换 |

前端拿到的错误是序列化后的值，不是 `Error` 实例：

```ts
try {
  await invoke("create_note", { input });
} catch (error) {
  const message = typeof error === "string" ? error : JSON.stringify(error);
  // 展示或记录
}
```

不要在前端依赖错误字符串做流程判断；需要区分错误码时，返回结构化错误：

```rust
#[derive(Serialize)]
struct CommandError {
    code: &'static str,
    message: String,
}
```

## 六、路径与配置

```rust
use tauri::Manager;

#[tauri::command]
fn data_dir(app: tauri::AppHandle) -> Result<String, String> {
    let path = app.path().app_data_dir().map_err(|e| e.to_string())?;
    Ok(path.display().to_string())
}
```

常用目录：`app_data_dir`、`app_config_dir`、`app_local_data_dir`、`app_cache_dir`、`resource_dir`、`temp_dir`。不要硬编码 `C:\Users\...` 或 `/Users/...`。

## 七、日志

```rust
tracing::info!(path = %path, "importing file");
tracing::error!(?err, "import failed");
```

初始化：

```rust
tracing_subscriber::fmt()
    .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
    .init();
```

或在 `lib.rs` 中接入 `tauri_plugin_log`，统一收集 Rust 与前端日志。日志中避免写入密码、令牌、完整用户路径。
