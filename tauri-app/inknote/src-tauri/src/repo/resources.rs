//! 资源/附件 Repository：文件实体存磁盘，库中只存元数据。

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use chrono::Datelike;

use rusqlite::{params, Connection, OptionalExtension};
use uuid::Uuid;

use crate::db::now_ms;
use crate::error::{AppError, AppResult};
use crate::models::{LinkDoc, Resource};

const IMAGE_EXT: &[&str] = &[
    ".png", ".jpg", ".jpeg", ".gif", ".webp", ".bmp", ".svg", ".ico", ".avif",
];

fn row_to_resource(row: &rusqlite::Row<'_>) -> rusqlite::Result<Resource> {
    Ok(Resource {
        id: row.get(0)?,
        name: row.get(1)?,
        rel_path: row.get(2)?,
        mime: row.get(3)?,
        size: row.get(4)?,
        kind: row.get(5)?,
        created_at: row.get(6)?,
        doc_count: None,
    })
}

fn ext_of(name: &str) -> String {
    Path::new(name)
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

fn rel_path_for(name: &str) -> String {
    let now = chrono::Local::now();
    let month = format!("{}-{:02}", now.year(), now.month());
    let unique = Uuid::new_v4().simple().to_string()[..8].to_string();
    format!("{month}/{unique}-{name}")
}

/// 拼接绝对路径并防止路径穿越。
pub fn absolute_path(attachments_dir: &Path, rel_path: &str) -> AppResult<PathBuf> {
    let full = attachments_dir.join(rel_path);
    let canonical_root = attachments_dir.canonicalize().unwrap_or_else(|_| attachments_dir.to_path_buf());
    let canonical_full = full.canonicalize().unwrap_or(full.clone());
    if !canonical_full.starts_with(&canonical_root) {
        return Err(AppError::Invalid("非法的资源路径".into()));
    }
    Ok(full)
}

/// 保存字节流为资源（剪贴板粘贴图片 / 拖放）。
pub fn save_bytes(conn: &Connection, attachments_dir: &Path, name: &str, mime: &str, bytes: &[u8]) -> AppResult<Resource> {
    let safe_name = name.replace(['\\', '/', ':', '*', '?', '"', '<', '>', '|'], "_");
    let safe_name = if safe_name.is_empty() { "未命名".to_string() } else { safe_name };
    let rel = rel_path_for(&safe_name);
    let full = attachments_dir.join(&rel);
    std::fs::create_dir_all(full.parent().unwrap())?;
    std::fs::write(&full, bytes)?;

    let ext = ext_of(&safe_name);
    let row = conn
        .query_row(
            "INSERT INTO resources (name, rel_path, mime, size, kind, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6) RETURNING id, name, rel_path, mime, size, kind, created_at",
            params![
                safe_name,
                rel,
                if mime.is_empty() { guess_mime(&ext) } else { mime.to_string() },
                bytes.len() as i64,
                if IMAGE_EXT.contains(&ext.as_str()) || mime.starts_with("image/") { "image" } else { "file" },
                now_ms()
            ],
            row_to_resource,
        )
        .optional()?;
    row.ok_or_else(|| AppError::Invalid("保存资源失败".into()))
}

pub fn guess_mime(ext: &str) -> String {
    let map: &[(&str, &str)] = &[
        (".png", "image/png"),
        (".jpg", "image/jpeg"),
        (".jpeg", "image/jpeg"),
        (".gif", "image/gif"),
        (".webp", "image/webp"),
        (".svg", "image/svg+xml"),
        (".pdf", "application/pdf"),
        (".md", "text/markdown"),
        (".txt", "text/plain"),
    ];
    map.iter().find(|(e, _)| *e == ext).map(|(_, m)| m.to_string()).unwrap_or_else(|| "application/octet-stream".to_string())
}

pub fn resolve_resource_path(conn: &Connection, attachments_dir: &Path, id: i64) -> AppResult<(PathBuf, String)> {
    let row = conn
        .query_row("SELECT rel_path, mime FROM resources WHERE id = ?1", params![id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })
        .optional()?;
    let Some((rel_path, mime)) = row else {
        return Err(AppError::NotFound(format!("资源 #{id} 不存在")));
    };
    Ok((absolute_path(attachments_dir, &rel_path)?, mime))
}

pub fn import_paths(conn: &Connection, attachments_dir: &Path, paths: &[String]) -> AppResult<Vec<Resource>> {
    let mut created = Vec::new();
    for src in paths {
        let stat = std::fs::metadata(src)?;
        if !stat.is_file() {
            continue;
        }
        let name = Path::new(src)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "未命名".to_string());
        let rel = rel_path_for(&name);
        let dest = attachments_dir.join(&rel);
        std::fs::create_dir_all(dest.parent().unwrap())?;
        std::fs::copy(src, &dest)?;

        let ext = ext_of(&name);
        let row = conn
            .query_row(
                "INSERT INTO resources (name, rel_path, mime, size, kind, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6) RETURNING id, name, rel_path, mime, size, kind, created_at",
                params![
                    name,
                    rel,
                    guess_mime(&ext),
                    stat.len() as i64,
                    if IMAGE_EXT.contains(&ext.as_str()) { "image" } else { "file" },
                    now_ms()
                ],
                row_to_resource,
            )
            .optional()?;
        if let Some(resource) = row {
            created.push(resource);
        }
    }
    Ok(created)
}

pub fn list_resources(conn: &Connection, search: Option<&str>) -> AppResult<Vec<Resource>> {
    let rows = match search {
        Some(s) if !s.trim().is_empty() => {
            let mut stmt = conn.prepare(
                "SELECT id, name, rel_path, mime, size, kind, created_at FROM resources WHERE name LIKE ?1 ORDER BY created_at DESC",
            )?;
            let rows = stmt.query_map(params![format!("%{}%", s.trim())], row_to_resource)?;
            rows.collect::<rusqlite::Result<Vec<_>>>()?
        }
        _ => {
            let mut stmt = conn.prepare(
                "SELECT id, name, rel_path, mime, size, kind, created_at FROM resources ORDER BY created_at DESC",
            )?;
            let rows = stmt.query_map([], row_to_resource)?;
            rows.collect::<rusqlite::Result<Vec<_>>>()?
        }
    };

    let mut counts: HashMap<i64, i64> = HashMap::new();
    {
        let mut stmt = conn.prepare(
            "SELECT resource_id, COUNT(*) FROM doc_resources GROUP BY resource_id",
        )?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))?;
        for row in rows {
            let (id, count) = row?;
            counts.insert(id, count);
        }
    }
    Ok(rows.into_iter().map(|mut r| {
        r.doc_count = Some(counts.get(&r.id).copied().unwrap_or(0));
        r
    }).collect())
}

pub fn delete_resource(conn: &Connection, attachments_dir: &Path, id: i64) -> AppResult<bool> {
    let row = conn
        .query_row("SELECT rel_path FROM resources WHERE id = ?1", params![id], |r| r.get::<_, String>(0))
        .optional()?;
    let Some(rel_path) = row else { return Ok(false) };
    // 文件已不存在时忽略，继续清理元数据
    let _ = std::fs::remove_file(absolute_path(attachments_dir, &rel_path)?);
    conn.execute("DELETE FROM doc_resources WHERE resource_id = ?1", params![id])?;
    let changes = conn.execute("DELETE FROM resources WHERE id = ?1", params![id])?;
    Ok(changes > 0)
}

pub fn attach_doc(conn: &Connection, doc_id: i64, resource_id: i64) -> AppResult<bool> {
    conn.execute(
        "INSERT OR IGNORE INTO doc_resources (doc_id, resource_id) VALUES (?1, ?2)",
        params![doc_id, resource_id],
    )?;
    Ok(true)
}

pub fn detach_doc(conn: &Connection, doc_id: i64, resource_id: i64) -> AppResult<bool> {
    let changes = conn.execute(
        "DELETE FROM doc_resources WHERE doc_id = ?1 AND resource_id = ?2",
        params![doc_id, resource_id],
    )?;
    Ok(changes > 0)
}

pub fn docs_of_resource(conn: &Connection, resource_id: i64) -> AppResult<Vec<LinkDoc>> {
    let mut stmt = conn.prepare(
        "SELECT d.id, d.title, d.space_id FROM doc_resources dr JOIN docs d ON d.id = dr.doc_id WHERE dr.resource_id = ?1",
    )?;
    let rows = stmt.query_map(params![resource_id], |r| {
        Ok(LinkDoc { id: r.get(0)?, title: r.get(1)?, space_id: r.get(2)? })
    })?;
    rows.collect::<rusqlite::Result<Vec<_>>>().map_err(Into::into)
}

/// 附件目录总大小。
pub fn attachments_size(attachments_dir: &Path) -> i64 {
    crate::db::dir_size(attachments_dir)
}
