//! 知识库 Repository。

use rusqlite::{params, Connection, OptionalExtension};

use crate::db::now_ms;
use crate::error::AppResult;
use crate::models::Space;

fn row_to_space(row: &rusqlite::Row<'_>) -> rusqlite::Result<Space> {
    Ok(Space {
        id: row.get(0)?,
        name: row.get(1)?,
        icon: row.get(2)?,
        created_at: row.get(3)?,
    })
}

pub fn list_spaces(conn: &Connection) -> AppResult<Vec<Space>> {
    let mut stmt = conn.prepare("SELECT id, name, icon, created_at FROM spaces ORDER BY id")?;
    let rows = stmt.query_map([], row_to_space)?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(Into::into)
}

pub fn create_space(conn: &Connection, name: &str, icon: &str) -> AppResult<Space> {
    conn.query_row(
        "INSERT INTO spaces (name, icon, created_at) VALUES (?1, ?2, ?3) RETURNING id, name, icon, created_at",
        params![name, icon, now_ms()],
        row_to_space,
    )
    .optional()?
    .ok_or_else(|| crate::error::AppError::Invalid("创建知识库失败".into()))
}

pub fn rename_space(conn: &Connection, id: i64, name: &str, icon: &str) -> AppResult<bool> {
    let changes = conn.execute(
        "UPDATE spaces SET name = ?1, icon = ?2 WHERE id = ?3",
        params![name, icon, id],
    )?;
    Ok(changes > 0)
}

/// 删除知识库：级联删除其文件夹与文档（与原实现语义一致）。
pub fn remove_space(conn: &Connection, id: i64) -> AppResult<bool> {
    let existed = conn
        .query_row("SELECT id FROM spaces WHERE id = ?1", params![id], |r| r.get::<_, i64>(0))
        .optional()?
        .is_some();
    if !existed {
        return Ok(false);
    }
    conn.execute("DELETE FROM docs WHERE space_id = ?1", params![id])?;
    conn.execute("DELETE FROM folders WHERE space_id = ?1", params![id])?;
    conn.execute("DELETE FROM spaces WHERE id = ?1", params![id])?;
    Ok(true)
}
