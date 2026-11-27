# 数据库 crate（SQL/NoSQL、连接池、迁移）

## 概念与用途

- 异步 SQL：`sqlx`（编译期查询校验、async）、异步 ORM：`sea-orm`（基于 `sea-query`）。
- 同步 ORM：`diesel`（成熟、编译期类型安全；异步支持版本待核实）。
- 嵌入式：`rusqlite`（SQLite，同步）。
- NoSQL：`mongodb`、`redis` 官方驱动。
- 池化：`deadpool`（通用）、`bb8`（通用异步池）。

## 核心 API/配置

- `sqlx`：`PgPoolOptions::new().max_connections(10).connect(url).await?`；`query!` 宏在编译期连接数据库校验 SQL（需 `DATABASE_URL` 或 `.sqlx` 离线缓存），运行期动态 SQL 用 `query_as::<_, T>`。
- 事务：`let mut tx = pool.begin().await?; ...; tx.commit().await?;`；错误自动 rollback。
- `diesel`：schema.rs + `diesel::table!`；迁移由 `diesel_cli` 管理（版本待核实）。
- `sea-orm`：`Entity` 派生宏 + `MigratorTrait`；`sea-query` 可独立做动态 SQL 构造。
- `rusqlite::Connection::open(path)`；`params![]` 绑定参数，禁止字符串拼接 SQL。
- `mongodb::Client::with_uri_str(uri).await?`；`redis` 用 `redis::Client::open`、异步需 `aio` feature。

## Cargo.toml 依赖片段

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
sqlx = { version = "0.8", features = ["runtime-tokio-rustls", "sqlite", "macros"] }
# diesel = { version = "2", features = ["sqlite", "returning_clauses_for_sqlite_3_35"] }
sea-orm = { version = "1", features = ["sqlx-sqlite", "runtime-tokio-rustls", "macros"] }
rusqlite = { version = "0.31", features = ["bundled"] }  # bundled 在 Windows 免系统 SQLite
mongodb = "3"      # 以 docs.rs 为准
redis = { version = "0.27", features = ["tokio-comp"] }
deadpool = "0.12"
bb8 = "0.8"
```

## 可运行示例（中文注释）

```rust
use sqlx::{FromRow, SqlitePool};

#[derive(Debug, FromRow)]
struct User {
    id: i64,
    name: String,
}

async fn init(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    // SQLite 内存库；生产项目用迁移文件而非手写 DDL
    sqlx::query("CREATE TABLE IF NOT EXISTS users (id INTEGER PRIMARY KEY, name TEXT NOT NULL)")
        .execute(pool)
        .await?;
    Ok(())
}

async fn demo() -> Result<(), Box<dyn std::error::Error>> {
    let pool = SqlitePool::connect("sqlite::memory:").await?;
    init(&pool).await?;

    // 事务：任一步失败自动回滚
    let mut tx = pool.begin().await?;
    sqlx::query("INSERT INTO users (name) VALUES (?)")
        .bind("alice")
        .execute(&mut *tx)
        .await?;
    let users: Vec<User> = sqlx::query_as::<_, User>("SELECT id, name FROM users")
        .fetch_all(&mut *tx)
        .await?;
    tx.commit().await?;
    println!("users = {users:?}");
    Ok(())
}

#[tokio::main]
async fn main() {
    demo().await.unwrap();
}
```

## 常见坑与修复

- `sqlx::query!` 在 CI 无数据库时失败：提交 `.sqlx` 离线缓存并设置 `SQLX_OFFLINE=true`，或改用运行时 `query`。
- `&mut tx` 不实现 `Executor`，需传 `&mut *tx`（解引用），这是最常见的编译错误。
- `sqlx` 的 `Macros`/`migrate` feature 与所选数据库驱动要配套；缺 feature 报 `feature required` 编译错误。
- `diesel` 的 schema 由 CLI 从数据库生成；修改表结构后重新生成，不要手改 schema.rs。
- `rusqlite` 不启用 `bundled` 时依赖系统 SQLite；Windows 机器上路径与 DLL 部署易出问题，建议 `bundled`。
- `mongodb` 的 `serde` 派生字段默认 `Option` 缺失时报错；用 `#[serde(default)]`。
- `redis` `SET` 的过期参数顺序随版本有 `set_ex` / `set_nx` 等 API；以 docs.rs 为准，避免手写仅靠记忆的命令拼装。
- 连接池大小不是越大越好；SQLite 单写者，池过大会加剧锁竞争。

## 与其他方案对比

- `sqlx` vs `diesel`：前者异步原生、SQL 直观；后者类型系统严格、生态成熟。新异步服务优先 `sqlx`/`sea-orm`。
- `sea-orm` vs `sqlx`：ORM 提升 CRUD 效率但抽象成本更高；复杂报表 SQL 用 `sqlx` 或 `sea-query`。
- `rusqlite` vs `sqlx(sqlite)`：单进程本地存储用 `rusqlite`；统一异步接口用 `sqlx`。
- `deadpool` vs `bb8`：API 风格不同，按生态集成选择；`sqlx`/`sea-orm` 自带池，无需再套一层。
- 配置连接串见 [配置管理](crates-config.md)，异步运行时见 [Tokio](tokio.md)。

## 官方文档

- https://docs.rs/sqlx / https://docs.rs/diesel / https://docs.rs/sea-orm / https://docs.rs/sea-query
- https://docs.rs/rusqlite / https://docs.rs/mongodb / https://docs.rs/redis
- https://docs.rs/deadpool / https://docs.rs/bb8
- 相关：[错误处理](error-handling.md)、[Web 工程](web-engineering.md)
