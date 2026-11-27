# Web 工程实践（认证、安全、可观测、后台任务）

## 概念与用途

生产服务除了路由，还需：身份认证（JWT/OAuth2）、授权（RBAC）、密码存储（argon2/bcrypt）、限流、日志与追踪、连接池、缓存、消息队列、后台/定时任务、优雅关闭、健康检查、OpenAPI 文档与依赖注入。本文给出组件边界与关键配置，不展开全部实现。

## 核心 API/配置

- 认证：`jsonwebtoken::encode` / `decode` + `Validation`；token 放 `Authorization: Bearer <token>`；刷新令牌与访问令牌分离。
- OAuth2：用 `oauth2` crate 实现授权码流程（版本待核实）；不要自行实现签名/加密细节。
- 密码哈希：`argon2` / `bcrypt`；对每个密码生成随机 salt，登录用恒定时间比较。
- RBAC：角色/权限作为数据而非硬编码 if；中间件解析身份，handler 检查权限。
- 限流：`tower_governor` / `governor`（版本与 API 待核实），按 IP 或用户维度；网关层也可承担。
- 日志：见 [日志与错误处理](crates-logging-errors.md)；请求用 `TraceLayer` 关联 `request_id`。
- 连接池：见 [数据库 crate](crates-database.md)；配置最大连接与获取超时。
- 缓存：`redis` 作分布式缓存，进程内用 `moka` / `dashmap`（版本待核实）；注意缓存穿透/雪崩、过期时间随机化。
- 消息队列：RabbitMQ/Kafka 客户端按场景选型（Rust 客户端生态版本待核实）。
- 后台任务：`tokio::spawn` 仅适合进程内短期任务；可靠任务用队列 + worker。
- 定时任务：`tokio-cron-scheduler` 或 `tokio::time::interval`（版本待核实）。
- 优雅关闭：`axum::serve(...).with_graceful_shutdown(shutdown_signal())`，收到 Ctrl+C/SIGTERM 后停止接收新请求、等待在途请求完成。
- 健康检查：`/healthz`（存活）、`/readyz`（就绪，检查 DB/缓存）。
- OpenAPI：`utoipa` 派生宏生成 schema；`aide` 为替代方案（见 [Web crate 选型](web-crates.md)）。
- 依赖注入：Axum 用 `State` + `Arc` 传共享依赖；不用全局可变单例。

## Cargo.toml 依赖片段

```toml
[dependencies]
axum = { version = "0.8", features = ["macros"] }
tokio = { version = "1", features = ["full"] }
jsonwebtoken = "9"
argon2 = "0.5"
tower-http = { version = "0.6", features = ["trace", "request-id"] }
utoipa = { version = "5", features = ["axum_extras"] } # 版本/feature 以 docs.rs 为准
serde = { version = "1", features = ["derive"] }
tracing = "0.1"
```

## 可运行示例（中文注释）

```rust
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    routing::get,
    Router,
};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::{sync::Arc, time::SystemTime};

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: u64,
}

#[derive(Clone)]
struct AppState { secret: Arc<String> }

fn now_secs() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs()
}

async fn login(State(state): State<AppState>) -> Result<String, StatusCode> {
    // 真实项目：先校验密码哈希（argon2/bcrypt），再签发 token
    let claims = Claims { sub: "user-1".into(), exp: now_secs() + 3600 };
    encode(&Header::default(), &claims, &EncodingKey::from_bytes(state.secret.as_bytes()))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

async fn me(State(state): State<AppState>, headers: HeaderMap) -> Result<String, StatusCode> {
    let auth = headers.get("authorization").and_then(|v| v.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let token = auth.strip_prefix("Bearer ").ok_or(StatusCode::UNAUTHORIZED)?;
    let data = decode::<Claims>(
        token,
        &DecodingKey::from_bytes(state.secret.as_bytes()),
        &Validation::default(), // 默认校验 exp 与 HS256，生产需限定算法
    ).map_err(|_| StatusCode::UNAUTHORIZED)?;
    Ok(data.claims.sub)
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await; // Windows 下 Ctrl+C；Unix 还可监听 SIGTERM
}

#[tokio::main]
async fn main() {
    let state = AppState { secret: Arc::new("replace-me-in-production".into()) };
    let app = Router::new()
        .route("/login", get(login))
        .route("/me", get(me))
        .route("/healthz", get(|| async { "ok" }))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, app).with_graceful_shutdown(shutdown_signal()).await.unwrap();
}
```

## 常见坑与修复

- JWT 必须限定算法（`Validation::new(Algorithm::Hs256)`），否则存在算法混淆风险；密钥不要硬编码。
- `jsonwebtoken` 不校验 `aud`/`iss`，需手动设置 `Validation` 的对应字段。
- argon2/bcrypt 哈希成本要按硬件基准调整；不要使用 MD5/SHA 直接存密码。
- `tokio::spawn` 的任务在进程退出时被丢弃；重要后台任务用持久化队列。
- 优雅关闭时也要关闭连接池/通知 worker，否则资源泄漏。
- 限流中间件放在最外层之前要明确取真实客户端 IP；反向代理后需解析 `X-Forwarded-For`（注意伪造）。
- 健康检查不要依赖下游全部可用：`/healthz` 只判断进程存活，`/readyz` 才查依赖。
- OpenAPI 派生宏与框架版本强耦合；升级 axum 时同步升级 `utoipa` 对应 feature。

## 与其他方案对比

- JWT vs Session：无状态扩展性好，撤销困难；Session 可即时失效但需共享存储。
- argon2 vs bcrypt：argon2（Argon2id）抗 GPU 攻击更强，bcrypt 兼容性更好。
- 进程内缓存 vs Redis：前者延迟低但不共享；后者可共享、容量大，但有网络开销。
- 定时任务：`interval` 简单但不持久化；cron 调度器支持表达式但需确认维护状态。
- 概念背景见 [HTTP 基础](web-fundamentals.md)、[框架选择](web-frameworks.md)、[数据库](crates-database.md)。

## 官方文档

- https://docs.rs/jsonwebtoken / https://docs.rs/argon2 / https://docs.rs/bcrypt
- https://docs.rs/utoipa / https://docs.rs/aide / https://github.com/tokio-rs/axum
- https://docs.rs/tower-http / https://docs.rs/tracing
- 相关：[日志与错误](crates-logging-errors.md)、[Web crate 选型](web-crates.md)、[系统编程](systems-programming.md)
