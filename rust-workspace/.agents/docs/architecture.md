# 项目架构设计

Rust 项目架构围绕“ crate 边界 + trait 抽象 + 显式状态管理”展开。良好的架构让依赖方向单向、领域逻辑独立于 IO 细节、错误处理与配置策略统一。

## 单 Crate 与 Workspace

- 单 Crate：适合 CLI、小型服务、库。目录：`src/main.rs`、`src/lib.rs`、`src/modules/`。
- 多 Crate Workspace：适合大型系统，按领域或部署边界拆分。见 [Cargo 与 Workspace](cargo-workspace.md)。
- Library + Binary：库承载核心逻辑与公开 API，二进制只做参数解析、配置加载与启动。

```text
workspace/
├── Cargo.toml
├── crates/
│   ├── domain/     # 领域模型与业务规则，无 IO 依赖
│   ├── application/# 用例编排，依赖 domain
│   ├── infrastructure/ # 数据库、HTTP 客户端、消息队列
│   ├── api/        # HTTP 入口
│   └── cli/        # 命令行入口
```

## 分层架构

```text
API / CLI (入口层)
   ↓
Application Service (用例编排)
   ↓
Domain (实体、值对象、领域服务)
   ↑
Infrastructure (Repository 实现、外部服务)
```

依赖倒置：domain 定义 trait（如 `UserRepository`），infrastructure 提供实现。这样可以替换数据库或外部服务而不改业务逻辑。

## Clean Architecture / Hexagonal / DDD 基础

- **Clean Architecture**：同心圆结构，外层依赖内层；内层不依赖框架。
- **Hexagonal（Ports & Adapters）**：端口是 trait，适配器是外部系统实现；入站（HTTP/CLI）与出站（DB/消息）分离。
- **DDD 基础**：实体（有身份）、值对象（无身份、不可变）、聚合（一致性边界）、Repository（聚合持久化抽象）、领域事件。

Rust 中 trait 天然适合表达端口；枚举适合表达有限状态；`newtype` 模式（`struct UserId(Uuid)`）保证类型安全。

## Repository 与 Service

```rust
#[async_trait::async_trait]
pub trait UserRepository: Send + Sync {
    async fn find(&self, id: u64) -> anyhow::Result<Option<User>>;
    async fn save(&self, user: &User) -> anyhow::Result<()>;
}

pub struct UserService<R: UserRepository> { repo: R }

impl<R: UserRepository> UserService<R> {
    pub async fn rename(&self, id: u64, name: &str) -> anyhow::Result<()> {
        let mut user = self.repo.find(id).await?.ok_or_else(|| anyhow::anyhow!("not found"))?;
        user.set_name(name)?;
        self.repo.save(&user).await
    }
}
```

- Repository 只负责持久化细节，不含业务规则。
- Service/Use Case 编排流程、事务边界与业务规则。
- 简单项目可不用完整 DDD，但保持“领域逻辑不直接依赖框架类型”的原则。

## 状态管理与依赖注入

Rust Web 框架常用共享状态：Axum 的 `State<Arc<AppState>>`、Actix 的 `web::Data`。应用状态持有连接池、配置、外部客户端。依赖注入通过泛型参数、trait object 或构造函数注入实现，不需要反射框架。

## 错误处理与日志边界

- Domain 层返回领域错误枚举；Application 层聚合上下文；入口层转换为 HTTP 状态或 CLI 退出码。
- 使用 `tracing` 记录结构化日志；在入口处设置 subscriber。见 [错误处理与日志 Crate](crates-logging-errors.md)。
- 日志中避免记录敏感信息；错误链用 `anyhow` 保留根因。

## 常见坑

| 现象 | 原因 | 修复 |
|---|---|---|
| 领域层依赖框架类型 | 分层边界不清 | 用自定义类型 + trait 隔离 |
| trait 对象过多导致性能下降 | 滥用 dyn 分发 | 热路径用泛型静态分发 |
| 循环依赖 | crate 拆分不合理 | 提取公共 crate 或合并层级 |
| 状态散落各处 | 缺少统一 AppState | 集中构造并在入口注入 |
| 错误类型层层包装但无信息 | 每层重复包装 | 只在上层添加上下文 |

## 参考

- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- [Axum 示例](https://github.com/tokio-rs/axum/tree/main/examples)
- [Clean Architecture（Robert C. Martin）](https://www.amazon.com/Clean-Architecture-Craftsmans-Software-Design/dp/0134494164)
