---
name: tauri-database
description: Tauri 2 本地数据存储：SQLite、SQLx、rusqlite、tauri-plugin-sql、Store、Stronghold、JSON/IndexedDB 选型与数据访问层设计。当需要初始化数据库、写迁移、设计 Repository、处理并发/事务/备份或保存用户配置时使用。
---

# 数据库与本地存储

## Overview

桌面应用的数据方案通常分三层：

| 数据 | 方案 | 原因 |
|---|---|---|
| 结构化业务数据 | SQLite + SQLx / rusqlite | 事务、查询、迁移、可靠 |
| 用户设置/小状态 | `tauri-plugin-store` 或 JSON/TOML | 简单、可读、易迁移 |
| 密钥/令牌 | 系统凭据库（`keyring`）或 Stronghold | 不明文落盘 |

浏览器存储（`localStorage`、`IndexedDB`）可以用，但不适合作为关键业务数据的唯一来源：清缓存、WebView 数据目录变化、多窗口不同步都会造成问题。

## 方案对比

| 方案 | 运行位置 | 优点 | 缺点 | 适用 |
|---|---|---|---|---|
| SQLx | Rust | 异步、连接池、编译期 SQL 检查、迁移 | 需要写 Rust | 推荐默认 |
| rusqlite | Rust | 轻量、API 直接、`bundled` 自带 SQLite | 同步、需自行处理并发 | 小型工具 |
| tauri-plugin-sql | 前端调用 | 上手快、前端直接 CRUD | SQL 暴露给前端、权限与注入风险 | 原型、简单应用 |
| Store 插件 | Rust/前端 | 键值、JSON、简单 | 不适合复杂查询与大量数据 | 设置、窗口状态 |
| Stronghold | Rust/前端 | 加密存储 | 初始化复杂、需要密码管理 | 敏感数据 |
| localStorage | WebView | 零配置 | 容量小、易清、不同步 | 非关键 UI 状态 |
| IndexedDB | WebView | 容量较大 | 异步 API 复杂、仍属浏览器存储 | 缓存、离线草稿 |

## 推荐架构

```text
Command（参数校验、DTO 转换）
    → Service（业务规则、事务边界）
        → Repository（SQL、映射）
            → SqlitePool
```

原则：

- SQL 集中在 repository，不散落在命令与组件里。
- 事务在 service 层控制，保证一次业务操作的原子性。
- 数据库连接池由应用状态持有，不在每个命令里新建连接。
- 迁移文件随代码版本管理，启动时执行。

## 数据库位置

```rust
use tauri::Manager;

let dir = app.path().app_data_dir()?;
std::fs::create_dir_all(&dir)?;
let db_path = dir.join("app.db");
let url = format!("sqlite:{}?mode=rwc", db_path.display());
```

不要硬编码用户目录；`app_data_dir` 会随 `identifier` 变化。发布后修改 `identifier` 会导致旧数据"消失"。

## SQLx 初始化

```toml
[dependencies]
sqlx = { version = "0.8", features = ["runtime-tokio", "sqlite", "migrate", "chrono"] }
```

> 版本号仅示意（包括 SQLx、rusqlite 等），实际以 `cargo add` 解析到的当前稳定版本为准；feature 名称与 API 可能在次版本间变化，升级前查看变更日志。

```rust
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use std::str::FromStr;

pub async fn init_pool(db_path: &std::path::Path) -> Result<sqlx::SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::from_str(&format!("sqlite:{}", db_path.display()))?
        .create_if_missing(true)
        .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal)
        .foreign_keys(true);

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}
```

`sqlx::migrate!("./migrations")` 是编译期宏，迁移目录相对于 crate 根（`src-tauri`）。文件名形如 `20260101000000_create_notes.sql`。

## 迁移

```sql
-- src-tauri/migrations/20260101000000_create_notes.sql
CREATE TABLE IF NOT EXISTS notes (
    id          TEXT PRIMARY KEY NOT NULL,
    title       TEXT NOT NULL,
    content     TEXT NOT NULL DEFAULT '',
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_notes_updated_at ON notes (updated_at DESC);
```

规则：

- 已执行的迁移不要修改；新增迁移文件。
- 生产数据升级前先备份。
- 迁移失败要阻止应用继续写入，并给出可恢复提示。

## Repository 示例

```rust
#[derive(Debug, sqlx::FromRow)]
pub struct NoteRow {
    pub id: String,
    pub title: String,
    pub content: String,
    pub updated_at: i64,
}

pub struct NoteRepository<'a> {
    pub pool: &'a sqlx::SqlitePool,
}

impl<'a> NoteRepository<'a> {
    pub async fn list(&self, limit: i64) -> Result<Vec<NoteRow>, sqlx::Error> {
        sqlx::query_as::<_, NoteRow>(
            "SELECT id, title, content, updated_at FROM notes ORDER BY updated_at DESC LIMIT ?",
        )
        .bind(limit)
        .fetch_all(self.pool)
        .await
    }

    pub async fn insert(&self, row: &NoteRow) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO notes (id, title, content, updated_at) VALUES (?, ?, ?, ?)",
        )
        .bind(&row.id)
        .bind(&row.title)
        .bind(&row.content)
        .bind(row.updated_at)
        .execute(self.pool)
        .await?;
        Ok(())
    }
}
```

## 事务

```rust
pub async fn move_notes(
    pool: &sqlx::SqlitePool,
    from: &str,
    to: &str,
) -> Result<u64, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE notes SET category = ? WHERE category = ?")
        .bind(to)
        .bind(from)
        .execute(&mut *tx)
        .await?;
    let affected = sqlx::query("DELETE FROM categories WHERE name = ?")
        .bind(from)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    tx.commit().await?;
    Ok(affected)
}
```

## 并发与 WAL

- SQLite 默认单写多读；WAL 模式提升读写并发，但写仍是串行。
- 连接池 `max_connections` 不必很大；桌面应用 5–10 足够。
- 长事务会阻塞写入；把网络请求等慢操作放到事务外。
- 异步命令中不要用 `rusqlite` 阻塞运行时；用 `spawn_blocking` 或改 SQLx。

## rusqlite 方案

```toml
rusqlite = { version = "0.32", features = ["bundled"] }
```

```rust
use rusqlite::{params, Connection};

pub fn list_notes(conn: &Connection) -> rusqlite::Result<Vec<(String, String)>> {
    let mut stmt = conn.prepare("SELECT id, title FROM notes ORDER BY updated_at DESC")?;
    let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
    rows.collect()
}
```

适合：单线程访问、启动时一次性读写、嵌入式小工具。多线程共享需要 `Mutex<Connection>`，注意不要把锁跨越长时间操作。

## tauri-plugin-sql

```rust
tauri::Builder::default()
    .plugin(
        tauri_plugin_sql::Builder::default()
            .add_migrations("sqlite:app.db", migrations)
            .build(),
    )
```

```ts
import Database from "@tauri-apps/plugin-sql";

const db = await Database.load("sqlite:app.db");
const rows = await db.select("SELECT * FROM notes WHERE title LIKE ?", [`%${keyword}%`]);
await db.execute("INSERT INTO notes (id, title) VALUES ($1, $2)", [id, title]);
```

使用前提：capability 中加入 `sql:default`（以及需要的 `sql:allow-execute` / `sql:allow-select`）。风险是 SQL 与参数拼接暴露在前端；复杂业务仍建议后端 SQLx。

## 用户配置：Store / JSON / TOML

Store 插件：

```ts
import { load } from "@tauri-apps/plugin-store";

const store = await load("settings.json", { autoSave: true });
await store.set("theme", "dark");
const theme = await store.get<string>("theme");
```

Rust 侧 JSON/TOML：

```rust
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Settings {
    pub theme: String,
    pub recent_files: Vec<String>,
}
```

适合配置，不适合业务表。写入时使用临时文件 + 原子替换，避免中断导致文件损坏。

## 备份、恢复与加密

- 定期把 `.db`、`-wal`、`-shm` 一起复制，或在 SQLite 中使用 `VACUUM INTO 'backup.db'`。
- 恢复前关闭连接池，避免文件被占用。
- SQLite 默认不加密；需要加密时考虑 SQLCipher 构建（需确认 `sqlx`/`rusqlite` 的 SQLCipher 支持与分发许可），或把敏感字段单独用 Stronghold/系统凭据库保存。
- 不要把密码写在数据库里再"加密"成固定密钥，密钥必须来自用户或系统安全存储。

## References

- SQLx / rusqlite / 迁移 / WAL / 备份的详细代码：`references/sqlite.md`
- 插件清单：`../../docs/plugins-catalog.md`
- 安全：`../tauri-security/SKILL.md`
- Rust 数据库基础：`F:\rust-proj\rust-workspace\.agents\docs\crates-database.md`
