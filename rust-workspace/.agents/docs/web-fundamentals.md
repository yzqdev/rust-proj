# Web 基础概念（HTTP、Cookie/Session、CORS、REST、WebSocket、SSE）

## 概念与用途

- HTTP 方法：GET（读，安全幂等）、POST（创建/动作）、PUT（全量替换）、PATCH（局部更新）、DELETE（删除）；HEAD/OPTIONS 用于元信息与预检。
- 状态码：2xx 成功（200/201/204）、3xx 重定向（301/302/304）、4xx 客户端错（400/401/403/404/409/422/429）、5xx 服务端错（500/502/503）。
- Header：`Content-Type`、`Accept`、`Authorization`、`Cache-Control`、`Content-Length`；自定义头用 `X-` 前缀（历史惯例）。
- Cookie vs Session：Cookie 存客户端，Session 状态存服务端（cookie 仅存 session id）；JWT 是无状态方案（见 [Web 工程](web-engineering.md)）。
- CORS：浏览器同源策略；服务端通过 `Access-Control-Allow-Origin` 等响应头放行；预检 OPTIONS 由中间件处理。
- REST：资源用名词复数、HTTP 方法表达动作、状态码表达结果；版本可放路径 `/v1/` 或 Header。
- WebSocket：一次 HTTP 升级后双向长连接；SSE：`text/event-stream` 单向服务端推送；Multipart：文件上传常用编码。

## 核心 API/配置

- `axum::http::{StatusCode, HeaderMap, header}` 构造响应头；`Json<T>` / `Form<T>` / `Multipart` 提取请求体。
- `axum::response::IntoResponse` 实现自定义响应；`(StatusCode, HeaderMap, Json<T>)` 元组可直接返回。
- `tower_http::cors::{Any, CorsLayer}` 配置跨源；`tower_http::services::ServeDir` 提供静态文件。
- SSE 用 `axum::response::Sse` + `Stream`；WebSocket 用 `axum::ws::WebSocketUpgrade`（需 `ws` feature）。
- Multipart 用 `axum::extract::Multipart` 逐字段读取；上传大文件要配置 body limit 并流式落盘。

## Cargo.toml 依赖片段

```toml
[dependencies]
axum = { version = "0.8", features = ["ws", "multipart"] }
tokio = { version = "1", features = ["full"] }
tower-http = { version = "0.6", features = ["cors", "fs", "limit"] }
serde = { version = "1", features = ["derive"] }
tokio-stream = { version = "0.1", features = ["sync"] }
futures-util = "0.3"
```

## 可运行示例（中文注释）

```rust
use axum::{
    body::Body,
    extract::Request,
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde::Serialize;
use tower_http::cors::{Any, CorsLayer};

// 统一响应结构：code 为业务码，message 为人类可读信息
#[derive(Serialize)]
struct ApiResp<T> { code: i32, message: String, data: Option<T> }

impl<T: Serialize> IntoResponse for ApiResp<T> {
    fn into_response(self) -> Response {
        (StatusCode::OK, Json(self)).into_response()
    }
}

async fn health() -> ApiResp<&'static str> {
    ApiResp { code: 0, message: "ok".into(), data: Some("healthy") }
}

// 手工构造带 Header 的响应：下载文件时设置 Content-Disposition
async fn download() -> Response {
    let mut headers = axum::http::HeaderMap::new();
    headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=\"report.txt\""),
    );
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("text/plain"));
    (StatusCode::OK, headers, Body::from("report content")).into_response()
}

#[tokio::main]
async fn main() {
    let cors = CorsLayer::new()
        .allow_origin(Any) // 生产应限定具体域名，Any 仅用于演示
        .allow_methods(Any)
        .allow_headers(Any);
    let app = Router::new()
        .route("/health", get(health))
        .route("/download", get(download))
        .layer(cors);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
```

## 常见坑与修复

- `CorsLayer::allow_origin(Any)` 加 `allow_credentials(true)` 在浏览器中被拒绝；带凭证时必须列出具体 origin。
- Cookie 的 `Secure` 属性要求 HTTPS；本地 HTTP 调试时浏览器不会发送 Secure cookie。
- `Json<T>` 提取失败返回 422，默认错误体格式与自定义 `ApiResp` 不一致；需要统一错误时自定义 rejection handler。
- SSE 响应必须设置 `Content-Type: text/event-stream` 且保持连接；代理层（Nginx）需关闭缓冲。
- WebSocket 升级失败通常是遗漏 `ws` feature 或请求缺少 `Upgrade` 头；握手前检查头。
- Multipart 上传的默认 body limit（约 2 MB，待核实 axum 默认值）会拒绝大文件；用 `DefaultBodyLimit::max(...)` 调整。
- 静态文件服务用 `ServeDir` 时注意路径穿越；不要用用户路径直接拼接文件系统路径。
- 统一响应结构不要把 HTTP 状态码都设为 200；错误仍需 4xx/5xx，业务码放在 body。

## 与其他方案对比

- Cookie/Session vs JWT：前者服务端有状态、可即时失效；后者无状态、跨服务方便但撤销困难。
- WebSocket vs SSE：前者双向、适合聊天/协同；后者单向、基于 HTTP、易穿透代理，适合通知/进度流。
- REST vs RPC 风格：REST 强调资源与缓存语义；内部服务可用 gRPC/JSON-RPC 降低歧义。
- Multipart vs 预签名上传：小文件直传用 Multipart；大文件推荐对象存储预签名 URL，避免应用服务器中转。
- 认证与限流见 [Web 工程](web-engineering.md)；框架实现见 [Web 框架](web-frameworks.md)。

## 官方文档

- https://developer.mozilla.org/en-US/docs/Web/HTTP
- https://docs.rs/axum / https://docs.rs/tower-http
- https://developer.mozilla.org/en-US/docs/Web/API/Server-sent_events / https://developer.mozilla.org/en-US/docs/Web/API/WebSockets_API
- 相关：[网络 crate](crates-network.md)、[序列化](crates-serialization.md)、[Web crate 选型](web-crates.md)
