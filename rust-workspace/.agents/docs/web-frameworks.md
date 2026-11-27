# Web 框架对比与 Axum 实践

## 概念与用途

Rust 服务框架共同建立在 Tower `Service` 抽象与 Tokio 异步运行时之上。选型关注：路由/提取器 ergonomics、中间件生态、编译速度、维护活跃度（版本与状态以官方仓库 / docs.rs 为准）。

| 框架 | 特点 | 注意 |
|---|---|---|
| Axum | Tokio 官方团队维护，提取器模型清晰，tower 中间件复用 | 本文主线 |
| Actix Web | 成熟、性能强，自有 actor/runtime 体系 | 与 tower 生态互通有限 |
| Rocket | 声明式路由、表单友好 | 3.x 稳定版需确认（待核实） |
| Poem | API 简洁，内置 OpenAPI 支持 | 中间件 API 与 tower 不同 |
| Warp | filter 组合式路由 | 学习曲线较陡，维护状态待核实 |

## 核心 API/配置

- `Router::new().route("/users/:id", get(handler)).with_state(state)`；axum 0.8 使用 `:id` 路径参数语法（旧版 `{id}` 需迁移）。
- 提取器：`Path<T>`、`Query<T>`、`Json<T>`、`State<S>`、`Form<T>`、`TypedHeader`；请求体提取器必须放在最后一个参数。
- 状态共享：`Arc<AppState>` 实现 `Clone`；内部用 `DashMap` / `Mutex` / 数据库连接池。
- 中间件：`layer(TraceLayer::new_for_http())`、`CorsLayer`、`TimeoutLayer`；自定义 middleware 用 `tower::Layer` + `Service`。
- 错误处理：handler 返回 `Result<impl IntoResponse, AppError>`，`IntoResponse` 决定状态码与 JSON。

## Cargo.toml 依赖片段

```toml
[dependencies]
axum = "0.8"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
tower-http = { version = "0.6", features = ["trace", "cors"] }
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
```

## 可运行示例（中文注释）

```rust
use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::{net::SocketAddr, sync::Arc};
use tower_http::trace::TraceLayer;

#[derive(Clone)]
struct AppState {
    // 真实项目用数据库连接池；这里用 Mutex 演示共享状态
    notes: Arc<std::sync::Mutex<Vec<String>>>,
}

#[derive(Deserialize)]
struct CreateNote { text: String }

#[derive(Serialize)]
struct NoteResp { id: usize, text: String }

async fn list(State(state): State<AppState>) -> Json<Vec<NoteResp>> {
    let notes = state.notes.lock().unwrap();
    Json(notes.iter().enumerate().map(|(id, text)| NoteResp { id, text: text.clone() }).collect())
}

async fn create(
    State(state): State<AppState>,
    Json(payload): Json<CreateNote>,
) -> Result<(StatusCode, Json<NoteResp>), StatusCode> {
    if payload.text.trim().is_empty() {
        return Err(StatusCode::BAD_REQUEST); // 统一错误结构见 web-engineering.md
    }
    let mut notes = state.notes.lock().unwrap();
    notes.push(payload.text.clone());
    Ok((StatusCode::CREATED, Json(NoteResp { id: notes.len() - 1, text: payload.text })))
}

async fn get_one(Path(id): Path<usize>, State(state): State<AppState>) -> Result<Json<NoteResp>, StatusCode> {
    let notes = state.notes.lock().unwrap();
    notes.get(id)
        .map(|text| Json(NoteResp { id, text: text.clone() }))
        .ok_or(StatusCode::NOT_FOUND)
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().init();
    let state = AppState { notes: Arc::new(std::sync::Mutex::new(vec![])) };
    let app = Router::new()
        .route("/notes", get(list).post(create))
        .route("/notes/{id}", get(get_one)) // axum 0.8 用花括号语法
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
```

## 常见坑与修复

- axum 0.7/0.8 的路径参数语法与旧版不同；`route("/x/{id}")` 与 `route("/x/:id")` 按所用版本选择，混用会 panic。
- `Json<T>` 要求 `T: DeserializeOwned`；请求体过大需用 `DefaultBodyLimit` 调整。
- handler 参数中 `Json` 必须是最后一个提取器，因为消费请求体只能消费一次。
- `std::sync::Mutex` 在 async handler 中持锁跨 `.await` 会阻塞 runtime；要么不跨 await 持锁，要么用 `tokio::sync::Mutex`。
- `with_state` 顺序影响类型推断；先 `route` 再 `with_state` 是常见写法，嵌套 Router 也需各自提供 state。
- `axum::serve` 的优雅关闭需用 `with_graceful_shutdown(signal)`，见 [Web 工程](web-engineering.md)。
- 中间件 feature 缺失导致 `unresolved import tower_http::...`；按 docs.rs features 表开启。

## 与其他方案对比

- Axum vs Actix Web：Axum 与 tower/tokio 生态一致，自定义中间件复用性高；Actix Web 自有体系成熟但迁移成本更高。
- Axum vs Poem：Poem 内置 OpenAPI/认证宏，快速开发更省事；Axum 生态更贴合 Tokio 官方栈。
- Warp 的 filter 组合灵活但类型复杂，错误信息可读性较差。
- 路由与 HTTP 概念见 [HTTP 基础](web-fundamentals.md)；生产要素见 [Web 工程](web-engineering.md)、[Web crate 选型](web-crates.md)。

## 官方文档

- https://github.com/tokio-rs/axum / https://docs.rs/axum
- https://actix.rs / https://rocket.rs / https://github.com/poem-web/poem / https://github.com/seanmonstar/warp
- https://docs.rs/tower / https://docs.rs/tower-http
- 相关：[Tokio](tokio.md)、[并发](concurrency.md)、[错误处理](error-handling.md)
