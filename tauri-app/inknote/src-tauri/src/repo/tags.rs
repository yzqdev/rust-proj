//! 标签 Repository（全局标签）。

use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppResult;
use crate::models::TagInfo;

fn row_to_tag(row: &rusqlite::Row<'_>) -> rusqlite::Result<TagInfo> {
    Ok(TagInfo {
        id: row.get(0)?,
        name: row.get(1)?,
        color: row.get(2)?,
    })
}

pub fn list_tags(conn: &Connection) -> AppResult<Vec<TagInfo>> {
    let mut stmt = conn.prepare("SELECT id, name, color FROM tags ORDER BY name")?;
    let rows = stmt.query_map([], row_to_tag)?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(Into::into)
}

/// 创建标签；同名（不区分大小写）已存在时返回已有标签。
pub fn create_tag(conn: &Connection, name: &str, color: &str) -> AppResult<TagInfo> {
    let existing = conn
        .query_row(
            "SELECT id, name, color FROM tags WHERE LOWER(name) = LOWER(?1)",
            params![name],
            row_to_tag,
        )
        .optional()?;
    if let Some(tag) = existing {
        return Ok(tag);
    }
    conn.query_row(
        "INSERT INTO tags (name, color) VALUES (?1, ?2) RETURNING id, name, color",
        params![name, color],
        row_to_tag,
    )
    .optional()?
    .ok_or_else(|| crate::error::AppError::Invalid("创建标签失败".into()))
}

pub fn rename_tag(conn: &Connection, id: i64, name: &str, color: &str) -> AppResult<bool> {
    let changes = conn.execute("UPDATE tags SET name = ?1, color = ?2 WHERE id = ?3", params![name, color, id])?;
    Ok(changes > 0)
}

/// 删除标签并清理文档/任务关联。
pub fn delete_tag(conn: &Connection, id: i64) -> AppResult<bool> {
    let changes = conn.execute("DELETE FROM tags WHERE id = ?1", params![id])?;
    conn.execute("DELETE FROM doc_tags WHERE tag_id = ?1", params![id])?;
    conn.execute("DELETE FROM task_tags WHERE tag_id = ?1", params![id])?;
    Ok(changes > 0)
}
