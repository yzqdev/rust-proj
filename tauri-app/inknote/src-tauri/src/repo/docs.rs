//! 文档 Repository：CRUD、双向链接、版本快照。

use rusqlite::{params, Connection, OptionalExtension};

use crate::db::now_ms;
use crate::error::{AppError, AppResult};
use crate::models::{Doc, DocDetail, DocSummary, DocVersion, LinkDoc, TagInfo};

const SNAPSHOT_INTERVAL_MS: i64 = 10 * 60 * 1000;
const MAX_VERSIONS: usize = 20;

fn row_to_summary(row: &rusqlite::Row<'_>) -> rusqlite::Result<DocSummary> {
    Ok(DocSummary {
        id: row.get(0)?,
        space_id: row.get(1)?,
        folder_id: row.get(2)?,
        title: row.get(3)?,
        favorite: row.get::<_, i64>(4)? == 1,
        pinned: row.get::<_, i64>(5)? == 1,
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
        tags: None,
    })
}

fn row_to_doc(row: &rusqlite::Row<'_>) -> rusqlite::Result<Doc> {
    Ok(Doc {
        id: row.get(0)?,
        space_id: row.get(1)?,
        folder_id: row.get(2)?,
        title: row.get(3)?,
        content: row.get(4)?,
        favorite: row.get::<_, i64>(5)? == 1,
        pinned: row.get::<_, i64>(6)? == 1,
        created_at: row.get(7)?,
        updated_at: row.get(8)?,
    })
}

// ---------------- 查询 ----------------

#[derive(Default)]
pub struct ListOptions {
    pub space_id: Option<i64>,
    pub folder_id: Option<Option<i64>>,
    pub favorite: bool,
    pub search: Option<String>,
}

pub fn list_docs(conn: &Connection, options: &ListOptions) -> AppResult<Vec<DocSummary>> {
    let mut sql = String::from("SELECT id, space_id, folder_id, title, favorite, pinned, created_at, updated_at FROM docs WHERE 1=1");
    let mut binds: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();

    if let Some(space_id) = options.space_id {
        sql.push_str(" AND space_id = ?");
        binds.push(Box::new(space_id));
    }
    match options.folder_id {
        Some(Some(folder_id)) => {
            sql.push_str(" AND folder_id = ?");
            binds.push(Box::new(folder_id));
        }
        Some(None) => sql.push_str(" AND folder_id IS NULL"),
        None => {}
    }
    if options.favorite {
        sql.push_str(" AND favorite = 1");
    }
    if let Some(search) = &options.search {
        if !search.trim().is_empty() {
            sql.push_str(" AND title LIKE ?");
            binds.push(Box::new(format!("%{}%", search.trim())));
        }
    }
    sql.push_str(" ORDER BY pinned DESC, updated_at DESC");

    let refs: Vec<&dyn rusqlite::types::ToSql> = binds.iter().map(|b| b.as_ref()).collect();
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(refs.as_slice(), row_to_summary)?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(Into::into)
}

pub fn doc_tags_of(conn: &Connection, doc_id: i64) -> AppResult<Vec<TagInfo>> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.name, t.color FROM doc_tags dt JOIN tags t ON t.id = dt.tag_id WHERE dt.doc_id = ?1",
    )?;
    let rows = stmt.query_map(params![doc_id], |r| {
        Ok(TagInfo { id: r.get(0)?, name: r.get(1)?, color: r.get(2)? })
    })?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(Into::into)
}

pub fn outgoing_links_of(conn: &Connection, doc_id: i64) -> AppResult<Vec<LinkDoc>> {
    let mut stmt = conn.prepare(
        "SELECT d.id, d.title, d.space_id FROM links l JOIN docs d ON d.id = l.to_doc_id WHERE l.from_doc_id = ?1",
    )?;
    let rows = stmt.query_map(params![doc_id], |r| {
        Ok(LinkDoc { id: r.get(0)?, title: r.get(1)?, space_id: r.get(2)? })
    })?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(Into::into)
}

pub fn backlinks_of(conn: &Connection, doc_id: i64) -> AppResult<Vec<LinkDoc>> {
    let mut stmt = conn.prepare(
        "SELECT d.id, d.title, d.space_id FROM links l JOIN docs d ON d.id = l.from_doc_id WHERE l.to_doc_id = ?1",
    )?;
    let rows = stmt.query_map(params![doc_id], |r| {
        Ok(LinkDoc { id: r.get(0)?, title: r.get(1)?, space_id: r.get(2)? })
    })?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(Into::into)
}

pub fn get_doc(conn: &Connection, id: i64) -> AppResult<Option<DocDetail>> {
    let row = conn
        .query_row(
            "SELECT id, space_id, folder_id, title, content, favorite, pinned, created_at, updated_at FROM docs WHERE id = ?1",
            params![id],
            row_to_doc,
        )
        .optional()?;
    let Some(doc) = row else { return Ok(None) };
    Ok(Some(DocDetail {
        id: doc.id,
        space_id: doc.space_id,
        folder_id: doc.folder_id,
        title: doc.title,
        content: doc.content,
        favorite: doc.favorite,
        pinned: doc.pinned,
        created_at: doc.created_at,
        updated_at: doc.updated_at,
        tags: doc_tags_of(conn, id)?,
        outgoing_links: outgoing_links_of(conn, id)?,
        backlinks: backlinks_of(conn, id)?,
    }))
}

pub fn create_doc(conn: &Connection, space_id: i64, folder_id: Option<i64>, title: &str) -> AppResult<Doc> {
    let t = now_ms();
    conn.query_row(
        "INSERT INTO docs (space_id, folder_id, title, content, created_at, updated_at) VALUES (?1, ?2, ?3, '', ?4, ?4) RETURNING id, space_id, folder_id, title, content, favorite, pinned, created_at, updated_at",
        params![space_id, folder_id, title, t],
        row_to_doc,
    )
    .optional()?
    .ok_or_else(|| AppError::Invalid("创建文档失败".into()))
}

// ---------------- 双向链接 ----------------

/// 解析 [[标题]] 为文档 id 列表（优先同空间同名文档）。
fn resolve_links(conn: &Connection, content: &str, space_id: i64, self_id: i64) -> AppResult<Vec<i64>> {
    let mut found: Vec<i64> = Vec::new();
    let mut rest = content;
    while let Some(start) = rest.find("[[") {
        let after = &rest[start + 2..];
        let Some(end_rel) = after.find("]]") else { break };
        let target = after[..end_rel].trim();
        rest = &after[end_rel + 2..];
        if target.is_empty() || target.contains('[') || target.contains(']') {
            continue;
        }
        let mut stmt = conn.prepare("SELECT id, space_id FROM docs WHERE LOWER(title) = LOWER(?1)")?;
        let matches: Vec<(i64, i64)> = stmt
            .query_map(params![target], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        let best = matches
            .iter()
            .find(|(id, _)| *id != self_id && *id == space_id)
            .or_else(|| matches.iter().find(|(id, _)| *id != self_id));
        if let Some((id, _)) = best {
            if !found.contains(id) {
                found.push(*id);
            }
        }
    }
    Ok(found)
}

#[derive(Debug, serde::Serialize)]
pub struct SaveDocResult {
    pub doc: Doc,
    pub added_links: Vec<LinkDoc>,
    pub removed_link_ids: Vec<i64>,
}

fn refresh_links(conn: &Connection, doc_id: i64, space_id: i64, content: &str) -> AppResult<(Vec<LinkDoc>, Vec<i64>)> {
    let target_ids = resolve_links(conn, content, space_id, doc_id)?;

    let mut stmt = conn.prepare("SELECT id, to_doc_id FROM links WHERE from_doc_id = ?1")?;
    let current: Vec<(i64, i64)> = stmt
        .query_map(params![doc_id], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let current_ids: Vec<i64> = current.iter().map(|(_, to)| *to).collect();

    let to_add: Vec<i64> = target_ids.iter().filter(|t| !current_ids.contains(t)).copied().collect();
    let to_remove: Vec<i64> = current.iter().filter(|(_, to)| !target_ids.contains(to)).map(|(id, _)| *id).collect();

    if !to_add.is_empty() {
        let sql = format!(
            "INSERT INTO links (from_doc_id, to_doc_id) VALUES {}",
            std::iter::repeat("(?, ?)".to_string()).take(to_add.len()).collect::<Vec<_>>().join(",")
        );
        let mut binds: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();
        for tid in &to_add {
            binds.push(Box::new(doc_id));
            binds.push(Box::new(*tid));
        }
        let refs: Vec<&dyn rusqlite::types::ToSql> = binds.iter().map(|b| b.as_ref()).collect();
        conn.execute(&sql, refs.as_slice())?;
    }
    if !to_remove.is_empty() {
        let placeholders = to_remove.iter().map(|_| "?").collect::<Vec<_>>().join(",");
        let sql = format!("DELETE FROM links WHERE id IN ({placeholders})");
        conn.execute(&sql, rusqlite::params_from_iter(to_remove.iter()))?;
    }

    let mut added = Vec::new();
    for tid in &to_add {
        let d = conn
            .query_row(
                "SELECT id, title, space_id FROM docs WHERE id = ?1",
                params![tid],
                |r| Ok(LinkDoc { id: r.get(0)?, title: r.get(1)?, space_id: r.get(2)? }),
            )
            .optional()?;
        added.push(d.unwrap_or(LinkDoc { id: *tid, title: String::new(), space_id }));
    }
    Ok((added, to_remove))
}

// ---------------- 保存与版本 ----------------

pub fn save_doc(conn: &Connection, id: i64, title: &str, content: &str) -> AppResult<Option<SaveDocResult>> {
    let row = conn
        .query_row(
            "SELECT title, content, updated_at, space_id FROM docs WHERE id = ?1",
            params![id],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?, r.get::<_, i64>(3)?)),
        )
        .optional()?;
    let Some((old_title, old_content, old_updated_at, _space_id)) = row else {
        return Ok(None);
    };

    // 版本快照：距上次快照超过间隔且内容有变化
    if now_ms() - old_updated_at > SNAPSHOT_INTERVAL_MS && content != old_content {
        conn.execute(
            "INSERT INTO doc_versions (doc_id, title, content, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![id, old_title, old_content, old_updated_at],
        )?;
        prune_versions(conn, id)?;
    }

    let updated = conn
        .query_row(
            "UPDATE docs SET title = ?1, content = ?2, updated_at = ?3 WHERE id = ?4 RETURNING id, space_id, folder_id, title, content, favorite, pinned, created_at, updated_at",
            params![if title.is_empty() { "未命名".to_string() } else { title.to_string() }, content, now_ms(), id],
            row_to_doc,
        )
        .optional()?;
    let Some(doc) = updated else { return Ok(None) };
    let (added_links, removed_link_ids) = refresh_links(conn, id, doc.space_id, content)?;
    Ok(Some(SaveDocResult { doc, added_links, removed_link_ids }))
}

fn prune_versions(conn: &Connection, doc_id: i64) -> AppResult<()> {
    let mut stmt = conn.prepare("SELECT id FROM doc_versions WHERE doc_id = ?1 ORDER BY created_at DESC")?;
    let ids: Vec<i64> = stmt.query_map(params![doc_id], |r| r.get::<_, i64>(0))?.collect::<rusqlite::Result<_>>()?;
    let stale: Vec<i64> = ids.into_iter().skip(MAX_VERSIONS).collect();
    if !stale.is_empty() {
        let placeholders = stale.iter().map(|_| "?").collect::<Vec<_>>().join(",");
        let sql = format!("DELETE FROM doc_versions WHERE id IN ({placeholders})");
        conn.execute(&sql, rusqlite::params_from_iter(stale.iter()))?;
    }
    Ok(())
}

pub fn list_versions(conn: &Connection, doc_id: i64) -> AppResult<Vec<DocVersion>> {
    let mut stmt = conn.prepare(
        "SELECT id, doc_id, title, content, created_at FROM doc_versions WHERE doc_id = ?1 ORDER BY created_at DESC",
    )?;
    let rows = stmt.query_map(params![doc_id], |r| {
        Ok(DocVersion {
            id: r.get(0)?,
            doc_id: r.get(1)?,
            title: r.get(2)?,
            content: r.get(3)?,
            created_at: r.get(4)?,
        })
    })?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(Into::into)
}

pub fn restore_version(conn: &Connection, doc_id: i64, version_id: i64) -> AppResult<Option<Doc>> {
    let version = conn
        .query_row(
            "SELECT doc_id, title, content FROM doc_versions WHERE id = ?1",
            params![version_id],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)),
        )
        .optional()?;
    let Some((v_doc_id, v_title, v_content)) = version else { return Ok(None) };
    if v_doc_id != doc_id {
        return Ok(None);
    }
    let row = conn
        .query_row(
            "SELECT title, content FROM docs WHERE id = ?1",
            params![doc_id],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
        )
        .optional()?;
    let Some((old_title, old_content)) = row else { return Ok(None) };

    // 先快照当前内容，再恢复
    conn.execute(
        "INSERT INTO doc_versions (doc_id, title, content, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![doc_id, old_title, old_content, now_ms()],
    )?;
    prune_versions(conn, doc_id)?;

    let restored = conn
        .query_row(
            "UPDATE docs SET title = ?1, content = ?2, updated_at = ?3 WHERE id = ?4 RETURNING id, space_id, folder_id, title, content, favorite, pinned, created_at, updated_at",
            params![v_title, v_content, now_ms(), doc_id],
            row_to_doc,
        )
        .optional()?;
    let Some(doc) = restored else { return Ok(None) };
    refresh_links(conn, doc_id, doc.space_id, &doc.content)?;
    Ok(Some(doc))
}

pub fn resolve_by_title(conn: &Connection, title: &str) -> AppResult<Option<DocSummary>> {
    conn.query_row(
        "SELECT id, space_id, folder_id, title, favorite, pinned, created_at, updated_at FROM docs WHERE LOWER(title) = LOWER(?1) ORDER BY id LIMIT 1",
        params![title],
        row_to_summary,
    )
    .optional()
    .map_err(Into::into)
}

// ---------------- 其它 ----------------

pub fn move_doc(conn: &Connection, id: i64, folder_id: Option<i64>) -> AppResult<bool> {
    let changes = conn.execute("UPDATE docs SET folder_id = ?1, updated_at = ?2 WHERE id = ?3", params![folder_id, now_ms(), id])?;
    Ok(changes > 0)
}

pub fn set_favorite(conn: &Connection, id: i64, favorite: bool) -> AppResult<bool> {
    let changes = conn.execute("UPDATE docs SET favorite = ?1 WHERE id = ?2", params![favorite as i64, id])?;
    Ok(changes > 0)
}

pub fn set_pinned(conn: &Connection, id: i64, pinned: bool) -> AppResult<bool> {
    let changes = conn.execute("UPDATE docs SET pinned = ?1 WHERE id = ?2", params![pinned as i64, id])?;
    Ok(changes > 0)
}

/// 删除文档并清理关联（标签、版本、双向链接、资源关联）。
pub fn delete_doc(conn: &Connection, id: i64) -> AppResult<bool> {
    let changes = conn.execute("DELETE FROM docs WHERE id = ?1", params![id])?;
    conn.execute("DELETE FROM doc_tags WHERE doc_id = ?1", params![id])?;
    conn.execute("DELETE FROM doc_versions WHERE doc_id = ?1", params![id])?;
    conn.execute("DELETE FROM links WHERE from_doc_id = ?1", params![id])?;
    conn.execute("DELETE FROM links WHERE to_doc_id = ?1", params![id])?;
    conn.execute("DELETE FROM doc_resources WHERE doc_id = ?1", params![id])?;
    Ok(changes > 0)
}

pub fn set_doc_tags(conn: &Connection, doc_id: i64, tag_ids: &[i64]) -> AppResult<Vec<TagInfo>> {
    conn.execute("DELETE FROM doc_tags WHERE doc_id = ?1", params![doc_id])?;
    for tag_id in tag_ids {
        conn.execute("INSERT OR IGNORE INTO doc_tags (doc_id, tag_id) VALUES (?1, ?2)", params![doc_id, tag_id])?;
    }
    doc_tags_of(conn, doc_id)
}

/// 全量 tag → doc 映射（列表页一次性取，避免 N+1）。
pub fn tag_map_for_docs(conn: &Connection, doc_ids: &[i64]) -> AppResult<std::collections::HashMap<i64, Vec<TagInfo>>> {
    let mut map = std::collections::HashMap::new();
    if doc_ids.is_empty() {
        return Ok(map);
    }
    let placeholders = doc_ids.iter().map(|_| "?").collect::<Vec<_>>().join(",");
    let sql = format!(
        "SELECT dt.doc_id, t.id, t.name, t.color FROM doc_tags dt JOIN tags t ON t.id = dt.tag_id WHERE dt.doc_id IN ({placeholders})"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(rusqlite::params_from_iter(doc_ids.iter()), |r| {
        Ok((
            r.get::<_, i64>(0)?,
            TagInfo { id: r.get(1)?, name: r.get(2)?, color: r.get(3)? },
        ))
    })?;
    for row in rows {
        let (doc_id, tag) = row?;
        map.entry(doc_id).or_default().push(tag);
    }
    Ok(map)
}
