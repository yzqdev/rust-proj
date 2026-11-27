# 网络 crate（HTTP 客户端/服务端、WebSocket、DNS）

## 概念与用途

- 客户端：`reqwest`（高层、同步/异步）、`ureq`（轻量同步）、`hyper`（底层 HTTP 实现，服务端/客户端均可）。
- 服务中间件：`tower`（Service 抽象与中间件）、`tower-http`（CORS、压缩、静态文件、trace 等）。
- 服务端框架：`axum`（见 [Web 框架对比](web-frameworks.md)）。
- WebSocket：`tokio-tungstenite`（Tokio 异步）、`tungstenite`（同步）。
- 底层：`socket2` 配置 socket 选项；`hickory-resolver` 纯 Rust DNS 解析（旧名 trust-dns-resolver，待核实当前状态）。

## 核心 API/配置

- `reqwest::Client::builder().timeout(...).build()?`；复用 Client 复用连接池；`reqwest::Error` 区分超时/状态需手动检查 `status()`。
- 重试：reqwest 不内置通用重试；可用 `reqwest-middleware` + `reqwest-retry`（版本与 API 待核实），或手写有限次退避。
- 代理：`Client::builder().proxy(reqwest::Proxy::http("http://127.0.0.1:8080")?)`；Windows 上系统代理探测以 docs.rs 为准。
- `tower_http::trace::TraceLayer`、`CorsLayer`、`CompressionLayer`、`ServeDir`（需 `fs` feature）。
- `tokio_tungstenite::connect_async(url).await` 得到 `WebSocketStream`，用 `futures_util::{SinkExt, StreamExt}` 收发 `Message`。
- `hickory_resolver::AsyncResolver` 需要 Tokio runtime；`TokioAsyncResolver` 别名随版本变化，以 docs.rs 为准。

## Cargo.toml 依赖片段

```toml
[dependencies]
reqwest = { version = "0.12", features = ["json", "rustls-tls"] }
ureq = "2"
hyper = { version = "1", features = ["full"] }
tower = "0.5"
tower-http = { version = "0.6", features = ["trace", "cors", "fs", "compression-full"] }
axum = "0.8"              # 以 docs.rs 为准
tokio = { version = "1", features = ["full"] }
tokio-tungstenite = "0.26"
futures-util = "0.3"
socket2 = "0.5"
hickory-resolver = "0.24"  # 版本待核实
```

## 可运行示例（中文注释）

```rust
use axum::{routing::get, Router};
use std::net::SocketAddr;
use std::time::Duration;
use tower_http::trace::TraceLayer;

async fn health() -> &'static str {
    "ok"
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/health", get(health))
        .layer(TraceLayer::new_for_http()); // 记录请求/响应，配合 tracing 使用

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    println!("listening on {addr}");
    axum::serve(listener, app).await.unwrap();
}

// HTTP 客户端：复用 Client，设置超时，检查状态码
async fn fetch(url: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()?;
    let resp = client.get(url).send().await?.error_for_status()?;
    Ok(resp.text().await?)
}
```

## 常见坑与修复

- `reqwest` 默认 TLS 后端随版本/feature 可能变化；显式指定 `rustls-tls` 或 `native-tls` 避免跨平台编译差异。
- `reqwest::Error` 的 `status()` 可能为 `None`：4xx/5xx 默认不是 Err，需 `error_for_status()`。
- 超时要同时设置连接超时与总超时；`Timeout` 只覆盖总请求，`connect_timeout` 单独设置。
- WebSocket 的消息可能是 `Ping`/`Pong`/`Close`，业务循环必须处理，否则连接被服务端断开； tungstenite 自动回复 Ping（待核实版本行为）。
- `tower-http` 每个中间件需要对应 feature；缺 feature 时报“unresolved import”，按 docs.rs 的 features 表补齐。
- `axum::serve` 需要 `tokio` 的 `net`/`rt` feature；Windows 上优先 `rustls` 以避免系统 Schannel 差异。
- `hickory-resolver` 与 `tokio` 版本需匹配；解析器在 DNS 失败时返回 `ResolveError`，不要 `unwrap` 到生产路径。

## 与其他方案对比

- `reqwest` vs `ureq`：前者异步、功能全；后者同步、依赖少，适合 CLI 小工具。
- `hyper` vs `axum`：hyper 是 HTTP 协议层，axum 在其上提供路由/提取器；业务服务用 axum，需精细控制 HTTP/2 或底层连接时用 hyper/tower。
- `tokio-tungstenite` vs `tungstenite`：异步服务用前者；同步脚本用后者。
- `hickory-resolver` vs `std::net::ToSocketAddrs`：后者阻塞且依赖系统解析；异步服务用前者避免阻塞 runtime。
- 状态与中间件见 [Web 工程](web-engineering.md)、[Web crate 选型](web-crates.md)；DNS/网络底层见 [系统编程](systems-programming.md)。

## 官方文档

- https://docs.rs/reqwest / https://docs.rs/ureq / https://docs.rs/hyper
- https://docs.rs/tower / https://docs.rs/tower-http / https://github.com/tokio-rs/axum
- https://docs.rs/tokio-tungstenite / https://docs.rs/tungstenite / https://docs.rs/socket2 / https://docs.rs/hickory-resolver
- 相关：[异步基础](async-fundamentals.md)、[Tokio](tokio.md)、[HTTP 基础](web-fundamentals.md)
