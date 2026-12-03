//! 全局搜索 Repository：FTS5 全文检索 + LIKE 兜底（中文子串）。

use rusqlite::{params, Connection};

use crate::error::AppResult;
use crate::models::{SearchHit, SearchResults, TagInfo, Task};

/// 构造安全的 FTS5 查询：分词加引号 + 前缀匹配，防止语法注入。
fn fts_query(input: &str) -> String {
    let tokens: Vec<String> = input
        .replace(['"', '\'', '(', ')', '*', ':', '^'], " ")
        .split_whitespace()
        .filter(|t| !t.is_empty())
        .take(8)
        .map(|t| t.to_string())
        .collect();
    if tokens.is_empty() {
        return String::new();
    }
    tokens
        .iter()
        .map(|t| format!("\"{t}\"*"))
        .collect::<Vec<_>>()
        .join(" OR ")
}

pub fn global_search(conn: &Connection, query: &str) -> AppResult<SearchResults> {
    let raw = query.trim();
    let q = fts_query(raw);
    let like = format!("%{raw}%");

    // FTS 命中（分词可达）
    let fts_docs: Vec<SearchHit> = if q.is_empty() {
        Vec::new()
    } else {
        let mut stmt = conn.prepare(
            "SELECT d.id, d.title, snippet(docs_fts, 1, '⟨', '⟩', '…', 14) AS excerpt, d.updated_at AS updated_at
             FROM docs_fts JOIN docs AS d ON d.id = docs_fts.rowid
             WHERE docs_fts MATCH ?1
             ORDER BY bm25(docs_fts) LIMIT 30",
        )?;
        let rows = stmt.query_map(params![q], |r| {
            Ok(SearchHit {
                id: r.get(0)?,
                title: r.get(1)?,
                excerpt: r.get(2)?,
                updated_at: r.get(3)?,
            })
        })?;
        rows.collect::<rusqlite::Result<Vec<_>>>()?
    };

    // LIKE 兜底（CJK 无分词边界的子串查询）
    let like_rows: Vec<(i64, String, String, i64)> = {
        let mut stmt = conn.prepare(
            "SELECT id, title, content, updated_at FROM docs WHERE title LIKE ?1 OR content LIKE ?1 ORDER BY updated_at DESC LIMIT 30",
        )?;
        let rows = stmt.query_map(params![like], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, i64>(3)?))
        })?;
        rows.collect::<rusqlite::Result<Vec<_>>>()?
    };

    let mut merged: Vec<SearchHit> = fts_docs;
    let mut seen: Vec<i64> = merged.iter().map(|h| h.id).collect();
    for (id, title, content, updated_at) in like_rows {
        if seen.contains(&id) {
            continue;
        }
        let pos = content.find(raw);
        let excerpt = match pos {
            Some(p) => {
                // 按字符边界切片，避免中文截断越界
                let chars: Vec<char> = content.chars().collect();
                let cpos = content[..p].chars().count();
                let start = cpos.saturating_sub(20);
                let end = (cpos + raw.chars().count() + 20).min(chars.len());
                format!("…{}…", chars[start..end].iter().collect::<String>())
            }
            None => title.clone(),
        };
        merged.push(SearchHit { id, title, excerpt, updated_at });
        seen.push(id);
    }
    if merged.len() > 30 {
        merged.truncate(30);
    }

    // 任务：FTS + LIKE 合并 id
    let mut task_ids: Vec<i64> = Vec::new();
    if !q.is_empty() {
        let mut stmt = conn.prepare(
            "SELECT t.id FROM tasks_fts JOIN tasks AS t ON t.id = tasks_fts.rowid
             WHERE tasks_fts MATCH ?1 ORDER BY bm25(tasks_fts) LIMIT 20",
        )?;
        let rows = stmt.query_map(params![q], |r| r.get::<_, i64>(0))?;
        task_ids.extend(rows.collect::<rusqlite::Result<Vec<_>>>()?);
    }
    {
        let mut stmt = conn.prepare(
            "SELECT id FROM tasks WHERE title LIKE ?1 OR notes LIKE ?1 ORDER BY updated_at DESC LIMIT 20",
        )?;
        let rows = stmt.query_map(params![like], |r| r.get::<_, i64>(0))?;
        let hits: Vec<i64> = rows.collect::<rusqlite::Result<Vec<_>>>()?;
        for id in hits {
            if !task_ids.contains(&id) {
                task_ids.push(id);
            }
        }
    }

    let task_rows: Vec<Task> = if task_ids.is_empty() {
        Vec::new()
    } else {
        let mut tasks = crate::repo::tasks::tasks_by_ids(conn, &task_ids)?;
        // 保持搜索结果顺序
        let order: Vec<i64> = task_ids.iter().filter(|id| tasks.iter().any(|t| t.id == **id)).copied().collect();
        tasks.sort_by_key(|t| order.iter().position(|id| *id == t.id).unwrap_or(usize::MAX));
        tasks.truncate(20);
        tasks
    };

    let matched_tags: Vec<TagInfo> = {
        let mut stmt = conn.prepare("SELECT id, name, color FROM tags WHERE name LIKE ?1 LIMIT 10")?;
        let rows = stmt.query_map(params![like], |r| {
            Ok(TagInfo { id: r.get(0)?, name: r.get(1)?, color: r.get(2)? })
        })?;
        rows.collect::<rusqlite::Result<Vec<_>>>()?
    };

    Ok(SearchResults { docs: merged, tasks: task_rows, tags: matched_tags })
}
