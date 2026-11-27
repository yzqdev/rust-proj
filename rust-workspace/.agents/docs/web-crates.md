# Web crate 选型与版本核验

## 概念与用途

本文给出 Web 项目中常用 crate 的用途、选型理由与**版本核验方法**。本机 Rust 1.99.1 stable：crate 版本以 docs.rs / crates.io 当前值为准，本文所列 major 线仅作检索锚点，不承诺精确兼容矩阵。

| crate | 用途 | 备注 |
|---|---|---|
| `axum` | HTTP 路由与 handler | Tokio 官方栈 |
| `tower` / `tower-http` | Service 抽象 / 常用中间件 | 需按中间件开启 feature |
| `utoipa` | OpenAPI 3 schema 生成 | 与框架版本耦合 |
| `aide` | OpenAPI 替代方案 | API 风格不同 |
| `validator` | 结构体验证派生宏 | 与 serde 配合 |
| `jsonwebtoken` | JWT 签发/校验 | 需限定算法 |
| `argon2` / `bcrypt` | 密码哈希 | 参数需基准测试 |
| `lettre` | 邮件发送 | SMTP/传输 feature 按需 |
| `rustls` | TLS 后端 | 跨平台一致，无系统依赖 |
| `reqwest` | HTTP 客户端 | 内部服务调用 |

## 核心 API/配置

- 版本核验方式：
  1. `cargo search axum --limit 3`（需要网络）查看 crates.io 最新版本；
  2. 打开 `https://docs.rs/axum` 查看 latest 版本与 MSRV 标注；
  3. 项目内 `cargo tree -i axum` / `cargo update -p axum --dry-run`（需先有 lockfile）检查实际解析版本；
  4. 查看 crate 仓库 Releases 与 CHANGELOG 获取破坏性变更。
- 统一版本：在 workspace 根 `Cargo.toml` 的 `[workspace.dependencies]` 声明，成员用 `workspace = true`，见 [Cargo 工作区](cargo-workspace.md)。
- feature 选择：`rustls-tls` 避免 Windows Schannel / OpenSSL 系统依赖；`tower-http` 只开启实际使用的中间件 feature。

## Cargo.toml 依赖片段

```toml
[workspace.dependencies]
axum = "0.8"
tower = "0.5"
tower-http = { version = "0.6", features = ["trace", "cors"] }
utoipa = "5"
validator = "0.20"     # 以 docs.rs 为准
jsonwebtoken = "9"
argon2 = "0.5"
bcrypt = "0.15"
lettre = { version = "0.11", default-features = false, features = ["builder", "smtp", "tokio1-rustls-tls"] }
rustls = "0.23"
reqwest = { version = "0.12", default-features = false, features = ["json", "rustls-tls"] }

[dependencies]
axum.workspace = true
serde = { version = "1", features = ["derive"] }
```

## 可运行示例（中文注释）

```rust
use axum::{routing::get, Router};
use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Debug, Deserialize, Serialize, Validate)]
struct RegisterReq {
    #[validate(email)]       // 校验电子邮件格式
    email: String,
    #[validate(length(min = 8))]
    password: String,
}

fn validate_req(req: &RegisterReq) -> Result<(), String> {
    req.validate().map_err(|e| format!("参数错误: {e}")) // validator 的 Validate trait
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/health", get(|| async { "ok" }));
    let req = RegisterReq { email: "bad".into(), password: "123".into() };
    if let Err(msg) = validate_req(&req) {
        println!("{msg}"); // 业务中返回 400，而不是 panic
    }
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
```

## 常见坑与修复

- `validator` 与 `serde` 字段名不一致会导致校验不生效；保持两端命名策略一致。
- `utoipa` 的 `axum_extras` 等 feature 名随版本变化；升级前查 docs.rs 的 features 列表。
- `lettre` 默认 feature 可能引入 `native-tls`；跨平台优先 `tokio1-rustls-tls`。
- axum 0.7/0.8 的路径语法、` IntoResponse` 签名与旧版不同；不要混用教程版本。
- `rustls` 主版本与 `reqwest`/`hyper` 使用的 rustls 版本必须一致，否则出现 trait 不匹配。
- `jsonwebtoken` 9.x 的 `Validation::default()` 不一定满足业务 aud/iss 要求；显式设置。
- `cargo search` 需要网络；离线环境用 `cargo tree` 与已有 lockfile 判断可用版本。

## 与其他方案对比

| 需求 | 首选 | 备选 |
|---|---|---|
| HTTP 服务 | axum | actix-web、poem |
| 中间件 | tower-http | 框架自带中间件 |
| API 文档 | utoipa | aide |
| 参数校验 | validator | 手写校验函数 |
| 认证 | jsonwebtoken |Session + cookie |
| 密码哈希 | argon2 | bcrypt |
| 邮件 | lettre | 第三方 API（HTTP 调用） |
| TLS | rustls | native-tls |

- 框架横向对比见 [Web 框架](web-frameworks.md)；协议概念见 [HTTP 基础](web-fundamentals.md)；安全实践见 [Web 工程](web-engineering.md)。

## 官方文档

- https://docs.rs/axum / https://docs.rs/tower-http / https://docs.rs/utoipa / https://docs.rs/aide
- https://docs.rs/validator / https://docs.rs/jsonwebtoken / https://docs.rs/argon2 / https://docs.rs/bcrypt
- https://docs.rs/lettre / https://docs.rs/rustls / https://docs.rs/reqwest / https://crates.io
- 相关：[Cargo 工作区](cargo-workspace.md)、[开发效率工具](dev-tools.md)、[网络 crate](crates-network.md)
