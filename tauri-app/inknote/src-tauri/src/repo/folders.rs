//! 文件夹 Repository（支持多级，parent_id 为空表示根）。

use rusqlite::{params, Connection, OptionalExtension};

use crate::db::now_ms;
use crate::error::AppResult;
use crate::models::Folder;

fn row_to_folder(row: &rusqlite::Row<'_>) -> rusqlite::Result<Folder> {
    Ok(Folder {
        id: row.get(0)?,
        space_id: row.get(1)?,
        parent_id: row.get(2)?,
        name: row.get(3)?,
        sort_order: row.get(4)?,
        created_at: row.get(5)?,
    })
}

const COLUMNS: &str = "id, space_id, parent_id, name, sort_order, created_at";

pub fn list_folders(conn: &Connection, space_id: i64) -> AppResult<Vec<Folder>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM folders WHERE space_id = ?1 ORDER BY sort_order, name"
    ))?;
    let rows = stmt.query_map(params![space_id], row_to_folder)?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(Into::into)
}

pub fn create_folder(conn: &Connection, space_id: i64, parent_id: Option<i64>, name: &str) -> AppResult<Folder> {
    conn.query_row(
        &format!("INSERT INTO folders (space_id, parent_id, name, created_at) VALUES (?1, ?2, ?3, ?4) RETURNING {COLUMNS}"),
        params![space_id, parent_id, name, now_ms()],
        row_to_folder,
    )
    .optional()?
    .ok_or_else(|| crate::error::AppError::Invalid("创建文件夹失败".into()))
}

pub fn rename_folder(conn: &Connection, id: i64, name: &str) -> AppResult<bool> {
    let changes = conn.execute("UPDATE folders SET name = ?1 WHERE id = ?2", params![name, id])?;
    Ok(changes > 0)
}

pub fn move_folder(conn: &Connection, id: i64, parent_id: Option<i64>) -> AppResult<bool> {
    if parent_id == Some(id) {
        return Ok(false);
    }
    let changes = conn.execute("UPDATE folders SET parent_id = ?1 WHERE id = ?2", params![parent_id, id])?;
    Ok(changes > 0)
}

/// 递归收集 folder 及其全部后代 id。
pub fn collect_folder_ids(conn: &Connection, root_id: i64) -> AppResult<Vec<i64>> {
    let mut stmt = conn.prepare("SELECT id, parent_id FROM folders")?;
    let all: Vec<(i64, Option<i64>)> = stmt
        .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Option<i64>>(1)?)))?
        .collect::<rusqlite::Result<_>>()?;

    let mut ids = vec![root_id];
    let mut frontier = vec![root_id];
    while !frontier.is_empty() {
        let mut next = Vec::new();
        for (fid, parent) in &all {
            if parent.is_some() && frontier.contains(parent.as_ref().unwrap()) && !ids.contains(fid) {
                ids.push(*fid);
                next.push(*fid);
            }
        }
        frontier = next;
    }
    Ok(ids)
}

/// 删除文件夹：文件夹级联删除，其下文档上移到被删文件夹的父级（或根）。
pub fn remove_folder(conn: &Connection, id: i64) -> AppResult<bool> {
    let target = conn
        .query_row("SELECT id, parent_id FROM folders WHERE id = ?1", params![id], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, Option<i64>>(1)?))
        })
        .optional()?;
    let Some((_, parent_id)) = target else {
        return Ok(false);
    };

    let ids = collect_folder_ids(conn, id)?;
    for fid in &ids {
        conn.execute("UPDATE docs SET folder_id = ?1 WHERE folder_id = ?2", params![parent_id, fid])?;
        conn.execute("DELETE FROM folders WHERE id = ?1", params![fid])?;
    }
    Ok(true)
}
