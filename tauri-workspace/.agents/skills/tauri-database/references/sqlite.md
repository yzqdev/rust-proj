# SQLite 数据访问详解

## 一、数据目录与文件

```rust
use tauri::Manager;

pub fn database_path(app: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("app.db"))
}
```

SQLite 运行时会在同目录生成：

- `app.db`：主数据库
- `app.db-wal`：WAL 日志
- `app.db-shm`：共享内存索引

备份/复制时必须三者一起处理，或使用 SQLite 的备份机制。

## 二、连接池与 PRAGMA

```rust
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use std::str::FromStr;

pub async fn open_pool(path: &std::path::Path) -> Result<sqlx::SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::from_str(&format!("sqlite:{}", path.display()))?
        .create_if_missing(true)
        .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal)
        .synchronous(sqlx::sqlite::SqliteSynchronous::Normal)
        .busy_timeout(std::time::Duration::from_secs(5))
        .foreign_keys(true);

    SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await
}
```

常见 PRAGMA 取舍：

| PRAGMA | 作用 | 建议 |
|---|---|---|
| `journal_mode=WAL` | 读写并发更好 | 桌面应用默认开启 |
| `synchronous=NORMAL` | 减少 fsync | WAL 下通常可接受；断电容忍度换性能 |
| `foreign_keys=ON` | 外键约束 | 建议开启 |
| `busy_timeout` | 锁等待 | 设置几秒，避免立刻失败 |
| `cache_size` | 页缓存 | 大数据库可调 |

## 三、迁移

目录结构：

```text
src-tauri/
└── migrations/
    ├── 20260101000000_init.sql
    ├── 20260102000000_add_tags.sql
    └── 20260103000000_add_index.sql
```

启动时执行：

```rust
sqlx::migrate!("./migrations").run(&pool).await?;
```

- 迁移文件一旦发布不要修改；新增文件表达变更。
- 迁移中避免长时间锁表；大表变更考虑分步。
- 需要回滚时，SQLx 默认只前进；回滚要靠备份或额外脚本。
- 迁移失败应阻止应用进入正常写入流程，并提示用户备份/恢复。

## 四、Repository 与 DTO

```rust
#[derive(Debug, sqlx::FromRow)]
pub struct NoteRow {
    pub id: String,
    pub title: String,
    pub content: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteDto {
    pub id: String,
    pub title: String,
    pub content: String,
    pub updated_at: i64,
}

impl From<NoteRow> for NoteDto {
    fn from(row: NoteRow) -> Self {
        Self {
            id: row.id,
            title: row.title,
            content: row.content,
            updated_at: row.updated_at,
        }
    }
}
```

Repository 只负责 SQL 与行映射；DTO 转换放 service 或命令边界。

分页：

```rust
pub async fn page(
    pool: &sqlx::SqlitePool,
    offset: i64,
    limit: i64,
) -> Result<Vec<NoteRow>, sqlx::Error> {
    sqlx::query_as::<_, NoteRow>(
        "SELECT id, title, content, created_at, updated_at
         FROM notes ORDER BY updated_at DESC LIMIT ? OFFSET ?",
    )
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await
}
```

## 五、事务与并发

```rust
pub async fn import_notes(
    pool: &sqlx::SqlitePool,
    notes: Vec<(String, String)>,
) -> Result<usize, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let mut count = 0;
    for (id, title) in notes {
        sqlx::query("INSERT INTO notes (id, title, created_at, updated_at) VALUES (?, ?, ?, ?)")
            .bind(id)
            .bind(title)
            .bind(now_ms())
            .bind(now_ms())
            .execute(&mut *tx)
            .await?;
        count += 1;
    }
    tx.commit().await?;
    Ok(count)
}
```

批量导入用事务能把逐条 fsync 降为一次提交，速度差异明显。

并发注意：

- 写事务之间串行；不要在事务中 `await` 网络请求。
- 读多写少时 WAL 表现好；频繁写入仍可能遇到 `SQLITE_BUSY`，用 `busy_timeout` 与重试。
- 不要在主线程执行同步数据库操作。

## 六、rusqlite + spawn_blocking

```rust
pub struct Db(pub std::sync::Mutex<rusqlite::Connection>);

#[tauri::command]
pub async fn list_notes(state: tauri::State<'_, Db>) -> Result<Vec<NoteDto>, String> {
    let db = state.0.lock().map_err(|e| e.to_string())?;
    // 注意：这里仍然在异步命令中持有同步锁；数据量大时应把 Connection 移入阻塞任务
    let mut stmt = db
        .prepare("SELECT id, title FROM notes ORDER BY updated_at DESC")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok(NoteDto {
                id: row.get(0)?,
                title: row.get(1)?,
                content: String::new(),
                updated_at: 0,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())?;
    Ok(rows)
}
```

更稳妥的写法是把连接放入 `spawn_blocking`，或用独立线程 + channel 串行化写操作。不要跨 `.await` 持有 `MutexGuard`。

## 七、备份与恢复

使用 SQLite 官方备份方式：

```rust
let escaped = backup_path.to_string_lossy().replace('\'', "''");
sqlx::query(&format!("VACUUM INTO '{escaped}'"))
    .execute(pool)
    .await?;
```

或关闭连接池后复制 `app.db`、`-wal`、`-shm`。

恢复流程：

1. 停止写入（进入维护状态）。
2. 关闭连接池：`pool.close().await`。
3. 备份当前文件。
4. 替换数据库文件。
5. 重新打开连接池并执行完整性检查。

```rust
let result: (String,) = sqlx::query_as("PRAGMA integrity_check")
    .fetch_one(&pool)
    .await?;
```

## 八、tauri-plugin-sql 迁移

```rust
use tauri_plugin_sql::{Migration, MigrationKind};

let migrations = vec![Migration {
    version: 1,
    description: "create_notes",
    sql: "CREATE TABLE notes (id TEXT PRIMARY KEY, title TEXT NOT NULL);",
    kind: MigrationKind::Up,
}];

tauri::Builder::default().plugin(
    tauri_plugin_sql::Builder::default()
        .add_migrations("sqlite:app.db", migrations)
        .build(),
);
```

前端：

```ts
import Database from "@tauri-apps/plugin-sql";
const db = await Database.load("sqlite:app.db");
const rows = await db.select<{ id: string; title: string }[]>("SELECT id, title FROM notes");
```

注意：前端传入的 SQL 与参数同样要防止注入；不要把用户输入拼进 SQL 字符串。

## 九、Store 插件与配置文件

```ts
import { load } from "@tauri-apps/plugin-store";

const store = await load("settings.json", { autoSave: true });
await store.set("theme", "dark");
await store.save();
```

Rust 侧也可以用官方 `StoreExt` 访问同一文件。适合：

- 窗口布局、最近打开文件、语言、主题。
- 不适合列表、日志、关系数据。

写 JSON 配置时建议：

```rust
let tmp = path.with_extension("json.tmp");
tokio::fs::write(&tmp, serde_json::to_vec_pretty(&settings)?).await?;
tokio::fs::rename(&tmp, &path).await?;
```

## 十、测试

使用临时文件或内存数据库：

```rust
#[tokio::test]
async fn insert_and_list() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();

    sqlx::query("CREATE TABLE notes (id TEXT PRIMARY KEY, title TEXT NOT NULL)")
        .execute(&pool)
        .await
        .unwrap();

    // 调用 repository 并断言
}
```

内存数据库每个连接独立；连接池设为 1 或使用共享缓存 URI。迁移测试可用 `sqlx::migrate!` 在临时库上跑一遍。
