//! JSON 全量导入导出。

use serde::Deserialize;
use rusqlite::{params, Connection, OptionalExtension};

use crate::db::now_ms;
use crate::error::{AppError, AppResult};
use crate::models::{ExportPayload, ImportResult};

/// 导出全量数据为 ExportPayload。
pub fn export_payload(conn: &Connection) -> AppResult<ExportPayload> {
    let doc_rows: Vec<(i64, i64, Option<i64>, String, String, i64, i64, i64, i64)> = {
        let mut stmt = conn.prepare(
            "SELECT id, space_id, folder_id, title, content, favorite, pinned, created_at, updated_at FROM docs ORDER BY id",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?,
                r.get(5)?, r.get(6)?, r.get(7)?, r.get(8)?,
            ))
        })?;
        rows.collect::<rusqlite::Result<Vec<_>>>()?
    };
    let doc_tag_rows: Vec<(i64, String)> = {
        let mut stmt = conn.prepare(
            "SELECT dt.doc_id, t.name FROM doc_tags dt JOIN tags t ON t.id = dt.tag_id",
        )?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect::<rusqlite::Result<Vec<_>>>()?
    };
    let task_rows: Vec<(i64, String, String, String, i64, Option<i64>, Option<i64>, Option<i64>, i64, i64, i64, Option<i64>)> = {
        let mut stmt = conn.prepare(
            "SELECT id, title, notes, status, priority, due_date, parent_id, doc_id, sort_order, created_at, updated_at, completed_at FROM tasks ORDER BY id",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?,
                r.get(7)?, r.get(8)?, r.get(9)?, r.get(10)?, r.get(11)?,
            ))
        })?;
        rows.collect::<rusqlite::Result<Vec<_>>>()?
    };
    let task_tag_rows: Vec<(i64, String)> = {
        let mut stmt = conn.prepare(
            "SELECT tt.task_id, t.name FROM task_tags tt JOIN tags t ON t.id = tt.tag_id",
        )?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect::<rusqlite::Result<Vec<_>>>()?
    };

    let spaces = crate::repo::spaces::list_spaces(conn)?;
    let folders = {
        let mut stmt = conn.prepare("SELECT id, space_id, parent_id, name, sort_order, created_at FROM folders")?;
        let rows = stmt.query_map([], |r| {
            Ok(crate::models::Folder {
                id: r.get(0)?,
                space_id: r.get(1)?,
                parent_id: r.get(2)?,
                name: r.get(3)?,
                sort_order: r.get(4)?,
                created_at: r.get(5)?,
            })
        })?;
        rows.collect::<rusqlite::Result<Vec<_>>>()?
    };
    let tags = crate::repo::tags::list_tags(conn)?;

    Ok(ExportPayload {
        app: "inknote".to_string(),
        version: 2,
        exported_at: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
        spaces,
        folders,
        docs: doc_rows
            .into_iter()
            .map(|(id, space_id, folder_id, title, content, favorite, pinned, created_at, updated_at)| {
                crate::models::ExportDoc {
                    id,
                    space_id,
                    folder_id,
                    title,
                    content,
                    favorite: favorite == 1,
                    pinned: pinned == 1,
                    created_at,
                    updated_at,
                    tag_names: doc_tag_rows.iter().filter(|(doc_id, _)| *doc_id == id).map(|(_, n)| n.clone()).collect(),
                }
            })
            .collect(),
        tasks: task_rows
            .into_iter()
            .map(|(id, title, notes, status, priority, due_date, parent_id, doc_id, sort_order, created_at, updated_at, completed_at)| {
                crate::models::ExportTask {
                    id,
                    title,
                    notes,
                    status,
                    priority,
                    due_date,
                    parent_id,
                    doc_id,
                    sort_order,
                    created_at,
                    updated_at,
                    completed_at,
                    tag_names: task_tag_rows.iter().filter(|(task_id, _)| *task_id == id).map(|(_, n)| n.clone()).collect(),
                }
            })
            .collect(),
        tags,
    })
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)]
struct ImportDoc {
    id: Option<i64>,
    space_id: Option<i64>,
    folder_id: Option<i64>,
    title: Option<String>,
    content: Option<String>,
    favorite: Option<bool>,
    pinned: Option<bool>,
    created_at: Option<i64>,
    updated_at: Option<i64>,
    tag_names: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)]
struct ImportTask {
    id: Option<i64>,
    title: Option<String>,
    notes: Option<String>,
    status: Option<String>,
    priority: Option<i64>,
    due_date: Option<i64>,
    parent_id: Option<i64>,
    doc_id: Option<i64>,
    sort_order: Option<i64>,
    created_at: Option<i64>,
    updated_at: Option<i64>,
    completed_at: Option<i64>,
    tag_names: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ImportPayload {
    docs: Option<Vec<ImportDoc>>,
    tasks: Option<Vec<ImportTask>>,
    spaces: Option<Vec<serde_json::Value>>,
    folders: Option<Vec<serde_json::Value>>,
    tags: Option<Vec<serde_json::Value>>,
}

/// 导入 JSON 数据（与原实现语义一致：只导入文档/任务/标签，文件夹与空间仅统计）。
pub fn import_payload(conn: &Connection, raw: &str) -> AppResult<ImportResult> {
    let data: ImportPayload = serde_json::from_str(raw)
        .map_err(|e| AppError::Invalid(format!("文件格式不正确: {e}")))?;
    let docs = data.docs.ok_or_else(|| AppError::Invalid("文件格式不正确:缺少 docs 数组".into()))?;

    let now_t = now_ms();
    let mut skipped = 0i64;

    let ensure_tag = |conn: &Connection, name: &str| -> AppResult<i64> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Ok(0);
        }
        let existing = conn
            .query_row("SELECT id FROM tags WHERE LOWER(name) = LOWER(?1)", params![trimmed], |r| r.get::<_, i64>(0))
            .optional()?;
        if let Some(id) = existing {
            return Ok(id);
        }
        conn.query_row(
            "INSERT INTO tags (name, color) VALUES (?1, '#4c6ef5') RETURNING id",
            params![trimmed],
            |r| r.get(0),
        )
        .optional()?
        .ok_or_else(|| AppError::Invalid("创建标签失败".into()))
    };

    let space_id_of = |conn: &Connection, orig_id: Option<i64>| -> AppResult<i64> {
        if let Some(id) = orig_id {
            let existing = conn
                .query_row("SELECT id FROM spaces WHERE id = ?1", params![id], |r| r.get::<_, i64>(0))
                .optional()?;
            if let Some(id) = existing {
                return Ok(id);
            }
        }
        conn.query_row(
            "INSERT INTO spaces (name, icon, created_at) VALUES ('导入内容', '📥', ?1) RETURNING id",
            params![now_t],
            |r| r.get(0),
        )
        .optional()?
        .ok_or_else(|| AppError::Invalid("创建知识库失败".into()))
    };

    let mut imported_docs = 0i64;
    for doc in &docs {
        let title = doc.title.clone().filter(|t| !t.is_empty()).unwrap_or_else(|| "导入文档".to_string());
        let t = doc.created_at.unwrap_or(now_t);
        let row = conn
            .query_row(
                "INSERT INTO docs (space_id, folder_id, title, content, favorite, pinned, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8) RETURNING id",
                params![
                    space_id_of(conn, doc.space_id)?,
                    doc.folder_id,
                    title,
                    doc.content.clone().unwrap_or_default(),
                    doc.favorite.unwrap_or(false) as i64,
                    doc.pinned.unwrap_or(false) as i64,
                    t,
                    doc.updated_at.unwrap_or(t)
                ],
                |r| r.get::<_, i64>(0),
            )
            .optional()?;
        let Some(doc_id) = row else { continue };
        imported_docs += 1;
        for tag_name in doc.tag_names.clone().unwrap_or_default() {
            if let Ok(tag_id) = ensure_tag(conn, &tag_name) {
                if tag_id > 0 {
                    conn.execute("INSERT OR IGNORE INTO doc_tags (doc_id, tag_id) VALUES (?1, ?2)", params![doc_id, tag_id])?;
                }
            }
        }
    }

    let mut imported_tasks = 0i64;
    for task in data.tasks.clone().unwrap_or_default() {
        let title = task.title.clone().filter(|t| !t.is_empty());
        let Some(title) = title else {
            skipped += 1;
            continue;
        };
        let status = match task.status.as_deref() {
            Some("done") => "done",
            Some("doing") => "doing",
            _ => "todo",
        };
        let row = conn
            .query_row(
                "INSERT INTO tasks (title, notes, status, priority, due_date, parent_id, doc_id, sort_order, created_at, updated_at, completed_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11) RETURNING id",
                params![
                    title,
                    task.notes.clone().unwrap_or_default(),
                    status,
                    task.priority.unwrap_or(1),
                    task.due_date,
                    task.parent_id,
                    task.doc_id,
                    task.sort_order.unwrap_or(0),
                    task.created_at.unwrap_or(now_t),
                    task.updated_at.unwrap_or(now_t),
                    task.completed_at
                ],
                |r| r.get::<_, i64>(0),
            )
            .optional()?;
        let Some(task_id) = row else { continue };
        imported_tasks += 1;
        for tag_name in task.tag_names.clone().unwrap_or_default() {
            if let Ok(tag_id) = ensure_tag(conn, &tag_name) {
                if tag_id > 0 {
                    conn.execute("INSERT OR IGNORE INTO task_tags (task_id, tag_id) VALUES (?1, ?2)", params![task_id, tag_id])?;
                }
            }
        }
    }

    Ok(ImportResult {
        docs: imported_docs,
        tasks: imported_tasks,
        spaces: data.spaces.as_ref().map(|s| s.len() as i64).unwrap_or(0),
        folders: data.folders.as_ref().map(|f| f.len() as i64).unwrap_or(0),
        tags: data.tags.as_ref().map(|t| t.len() as i64).unwrap_or(0),
        skipped,
    })
}
