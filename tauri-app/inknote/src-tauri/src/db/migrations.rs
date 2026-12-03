//! 版本化迁移：迁移文件内嵌于二进制，启动时按序执行，逐条记录版本。
//!
//! 设计要点：
//! - 迁移 SQL 使用 `IF NOT EXISTS` 等幂等写法，对已迁移的库重复执行是安全的 no-op；
//! - 每条迁移在一个事务内执行，失败回滚并阻止应用继续；
//! - 版本记录在 `schema_migrations` 表；原 Drizzle 库（含 `__drizzle_migrations`）
//!   可直接打开，迁移按幂等 no-op 执行后重建 FTS 索引，不覆盖、不删除数据。

use rusqlite::Connection;

use crate::db::now_ms;
use crate::error::AppResult;

const MIGRATION_0001: (&str, &str) = ("0001", include_str!("migrations/0001_init.sql"));

const MIGRATIONS: &[(&str, &str)] = &[MIGRATION_0001];

pub fn run(conn: &mut Connection) -> AppResult<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version TEXT PRIMARY KEY,
            applied_at INTEGER NOT NULL
        )",
    )?;

    let mut applied: Vec<String> = Vec::new();
    {
        let mut stmt =
            conn.prepare("SELECT version FROM schema_migrations ORDER BY version")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        for row in rows {
            applied.push(row?);
        }
    }

    for (version, sql) in MIGRATIONS {
        if applied.iter().any(|v| v == version) {
            continue;
        }
        // 单条迁移包在事务中：失败回滚，不记录版本，应用不再继续
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, ?2)",
            rusqlite::params![version, now_ms()],
        )?;
        tx.commit()?;
    }
    Ok(())
}
