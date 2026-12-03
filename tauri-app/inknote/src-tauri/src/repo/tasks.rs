//! 任务 Repository：CRUD、子任务树、状态流转。

use std::collections::HashMap;

use chrono::{Local, TimeZone};
use rusqlite::{params, Connection, OptionalExtension};

use crate::db::now_ms;
use crate::error::AppResult;
use crate::models::{TagInfo, Task};

#[derive(Debug, Clone, Default)]
pub struct TaskFilter {
    pub status: Option<String>,
    pub priority: Option<i64>,
    pub tag_id: Option<i64>,
    pub due_scope: Option<String>,
    pub search: Option<String>,
}

/// 从前端传入的 JSON 构造过滤器（带校验）。
pub fn repo_filter_from_value(value: &serde_json::Value) -> AppResult<TaskFilter> {
    let mut f = TaskFilter::default();
    if let Some(v) = value.get("status") {
        let s = v
            .as_str()
            .filter(|s| ["todo", "doing", "done"].contains(s))
            .ok_or_else(|| crate::error::AppError::Invalid("无效的任务状态".into()))?;
        f.status = Some(s.to_string());
    }
    if let Some(v) = value.get("priority") {
        f.priority = Some(v.as_i64().ok_or_else(|| crate::error::AppError::Invalid("无效的优先级".into()))?);
    }
    if let Some(v) = value.get("tagId") {
        f.tag_id = Some(v.as_i64().ok_or_else(|| crate::error::AppError::Invalid("无效的标签参数".into()))?);
    }
    if let Some(v) = value.get("dueScope") {
        f.due_scope = Some(
            v.as_str()
                .filter(|s| ["today", "week", "overdue", "none"].contains(s))
                .ok_or_else(|| crate::error::AppError::Invalid("无效的日期范围".into()))?
                .to_string(),
        );
    }
    if let Some(v) = value.get("search") {
        f.search = Some(
            v.as_str()
                .ok_or_else(|| crate::error::AppError::Invalid("无效的搜索词".into()))?
                .to_string(),
        );
    }
    Ok(f)
}

fn row_to_task(row: &rusqlite::Row<'_>) -> rusqlite::Result<Task> {
    Ok(Task {
        id: row.get(0)?,
        title: row.get(1)?,
        notes: row.get(2)?,
        status: row.get(3)?,
        priority: row.get(4)?,
        due_date: row.get(5)?,
        parent_id: row.get(6)?,
        doc_id: row.get(7)?,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
        completed_at: row.get(10)?,
        tags: Vec::new(),
        children: Vec::new(),
    })
}

const TASK_COLUMNS: &str =
    "id, title, notes, status, priority, due_date, parent_id, doc_id, created_at, updated_at, completed_at";

pub(crate) fn tags_of(conn: &Connection, task_ids: &[i64]) -> AppResult<HashMap<i64, Vec<TagInfo>>> {
    let mut map = HashMap::new();
    if task_ids.is_empty() {
        return Ok(map);
    }
    let placeholders = task_ids.iter().map(|_| "?").collect::<Vec<_>>().join(",");
    let sql = format!(
        "SELECT tt.task_id, t.id, t.name, t.color FROM task_tags tt JOIN tags t ON t.id = tt.tag_id WHERE tt.task_id IN ({placeholders})"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(rusqlite::params_from_iter(task_ids.iter()), |r| {
        Ok((
            r.get::<_, i64>(0)?,
            TagInfo { id: r.get(1)?, name: r.get(2)?, color: r.get(3)? },
        ))
    })?;
    for row in rows {
        let (task_id, tag) = row?;
        map.entry(task_id).or_default().push(tag);
    }
    Ok(map)
}

pub(crate) fn attach_tags(tasks: &mut [Task], tag_map: &HashMap<i64, Vec<TagInfo>>) {
    for task in tasks.iter_mut() {
        task.tags = tag_map.get(&task.id).cloned().unwrap_or_default();
    }
}

fn fetch_tasks(conn: &Connection, where_sql: Option<&str>, binds: &[Box<dyn rusqlite::types::ToSql>]) -> AppResult<Vec<Task>> {
    let base = format!(
        "SELECT {TASK_COLUMNS} FROM tasks ORDER BY priority DESC, COALESCE(due_date, 9000000000000) ASC, created_at DESC"
    );
    let sql = match where_sql {
        Some(w) => format!("SELECT {TASK_COLUMNS} FROM tasks WHERE {w} ORDER BY priority DESC, COALESCE(due_date, 9000000000000) ASC, created_at DESC"),
        None => base,
    };
    let refs: Vec<&dyn rusqlite::types::ToSql> = binds.iter().map(|b| b.as_ref()).collect();
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(refs.as_slice(), row_to_task)?;
    let mut tasks: Vec<Task> = rows.collect::<rusqlite::Result<Vec<_>>>()?;
    let tag_map = tags_of(conn, tasks.iter().map(|t| t.id).collect::<Vec<_>>().as_slice())?;
    attach_tags(&mut tasks, &tag_map);
    Ok(tasks)
}

fn start_of_today() -> i64 {
    let today = Local::now().date_naive();
    Local
        .from_local_datetime(&today.and_hms_opt(0, 0, 0).unwrap())
        .unwrap()
        .timestamp_millis()
}

fn end_of_today() -> i64 {
    let today = Local::now().date_naive();
    Local
        .from_local_datetime(&today.and_hms_opt(23, 59, 59).unwrap())
        .unwrap()
        .timestamp_millis()
}

/// list 返回嵌套子任务的树（仅一层子任务即可满足看板/列表展示）。
pub fn list_tasks(conn: &Connection, filter: &TaskFilter) -> AppResult<Vec<Task>> {
    let mut conditions: Vec<String> = Vec::new();
    let mut binds: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();

    if let Some(status) = &filter.status {
        conditions.push("status = ?".to_string());
        binds.push(Box::new(status.clone()));
    }
    if let Some(priority) = filter.priority {
        conditions.push("priority = ?".to_string());
        binds.push(Box::new(priority));
    }
    if let Some(tag_id) = filter.tag_id {
        conditions.push("id IN (SELECT task_id FROM task_tags WHERE tag_id = ?)".to_string());
        binds.push(Box::new(tag_id));
    }
    match filter.due_scope.as_deref() {
        Some("today") => {
            conditions.push("due_date >= ?".to_string());
            binds.push(Box::new(start_of_today()));
            conditions.push("due_date <= ?".to_string());
            binds.push(Box::new(end_of_today()));
        }
        Some("week") => {
            conditions.push("due_date >= ?".to_string());
            binds.push(Box::new(start_of_today()));
            conditions.push("due_date <= ?".to_string());
            binds.push(Box::new(end_of_today() + 6 * 86_400_000));
        }
        Some("overdue") => {
            conditions.push("due_date < ?".to_string());
            binds.push(Box::new(start_of_today()));
        }
        Some("none") => conditions.push("due_date IS NULL".to_string()),
        _ => {}
    }
    if let Some(search) = &filter.search {
        if !search.trim().is_empty() {
            conditions.push("title LIKE ?".to_string());
            binds.push(Box::new(format!("%{}%", search.trim())));
        }
    }

    let where_sql = if conditions.is_empty() {
        None
    } else {
        Some(conditions.join(" AND "))
    };
    let flat = fetch_tasks(conn, where_sql.as_deref(), &binds)?;

    // 组装树：父任务 + 子任务
    let by_id: HashMap<i64, usize> = flat.iter().enumerate().map(|(i, t)| (t.id, i)).collect();
    let mut roots = Vec::new();
    let mut children_of: HashMap<i64, Vec<Task>> = HashMap::new();
    for task in flat {
        match task.parent_id.and_then(|p| by_id.get(&p)) {
            Some(_) => children_of.entry(task.parent_id.unwrap()).or_default().push(task),
            None => roots.push(task),
        }
    }
    for root in roots.iter_mut() {
        if let Some(children) = children_of.remove(&root.id) {
            root.children = children;
        }
    }
    Ok(roots)
}

fn get_row(conn: &Connection, id: i64) -> AppResult<Option<Task>> {
    conn.query_row(
        &format!("SELECT {TASK_COLUMNS} FROM tasks WHERE id = ?1"),
        params![id],
        row_to_task,
    )
    .optional()
    .map_err(Into::into)
}

fn one(conn: &Connection, id: i64) -> AppResult<Task> {
    let row = get_row(conn, id)?.ok_or_else(|| crate::error::AppError::NotFound(format!("任务 #{id} 不存在")))?;
    let tag_map = tags_of(conn, &[id])?;
    let mut task = row;
    task.tags = tag_map.get(&id).cloned().unwrap_or_default();
    Ok(task)
}

pub fn create_task(
    conn: &Connection,
    title: &str,
    notes: &str,
    priority: i64,
    due_date: Option<i64>,
    parent_id: Option<i64>,
    doc_id: Option<i64>,
) -> AppResult<Task> {
    let t = now_ms();
    let row = conn
        .query_row(
            &format!(
                "INSERT INTO tasks (title, notes, priority, due_date, parent_id, doc_id, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7) RETURNING {TASK_COLUMNS}"
            ),
            params![title, notes, priority, due_date, parent_id, doc_id, t],
            row_to_task,
        )
        .optional()?;
    let Some(task) = row else {
        return Err(crate::error::AppError::Invalid("创建任务失败".into()));
    };
    one(conn, task.id)
}

#[derive(Default)]
pub struct UpdateTaskPatch {
    pub title: Option<String>,
    pub notes: Option<String>,
    pub priority: Option<i64>,
    pub due_date: Option<Option<i64>>,
    pub status: Option<String>,
    pub doc_id: Option<Option<i64>>,
}

pub fn update_task(conn: &Connection, id: i64, patch: &UpdateTaskPatch) -> AppResult<Task> {
    get_row(conn, id)?.ok_or_else(|| crate::error::AppError::NotFound(format!("任务 #{id} 不存在")))?;

    let mut sets: Vec<String> = vec!["updated_at = ?".to_string()];
    let mut binds: Vec<Box<dyn rusqlite::types::ToSql>> = vec![Box::new(now_ms())];

    if let Some(title) = &patch.title {
        sets.push("title = ?".to_string());
        binds.push(Box::new(title.clone()));
    }
    if let Some(notes) = &patch.notes {
        sets.push("notes = ?".to_string());
        binds.push(Box::new(notes.clone()));
    }
    if let Some(priority) = patch.priority {
        sets.push("priority = ?".to_string());
        binds.push(Box::new(priority));
    }
    if let Some(due_date) = patch.due_date {
        sets.push("due_date = ?".to_string());
        binds.push(Box::new(due_date));
    }
    if let Some(doc_id) = patch.doc_id {
        sets.push("doc_id = ?".to_string());
        binds.push(Box::new(doc_id));
    }
    let cascade_done_children = patch.status.as_deref() == Some("done");
    if let Some(status) = &patch.status {
        sets.push("status = ?".to_string());
        binds.push(Box::new(status.clone()));
        sets.push("completed_at = ?".to_string());
        binds.push(Box::new(if status == "done" { Some(now_ms()) } else { None }));
    }

    // 完成父任务时同步完成子任务（与父任务更新同一事务语义，先执行级联再更新自身）
    if cascade_done_children {
        conn.execute(
            "UPDATE tasks SET status = 'done', completed_at = ?1, updated_at = ?1 WHERE parent_id = ?2 AND status != 'done'",
            params![now_ms(), id],
        )?;
    }

    let sql = format!("UPDATE tasks SET {} WHERE id = ?", sets.join(", "));
    let mut all_binds: Vec<&dyn rusqlite::types::ToSql> = binds.iter().map(|b| b.as_ref()).collect();
    all_binds.push(&id);
    conn.execute(&sql, all_binds.as_slice())?;
    one(conn, id)
}

pub fn set_task_status(conn: &Connection, id: i64, status: &str) -> AppResult<Task> {
    update_task(
        conn,
        id,
        &UpdateTaskPatch { status: Some(status.to_string()), ..Default::default() },
    )
}

pub fn set_task_tags(conn: &Connection, task_id: i64, tag_ids: &[i64]) -> AppResult<Task> {
    conn.execute("DELETE FROM task_tags WHERE task_id = ?1", params![task_id])?;
    for tag_id in tag_ids {
        conn.execute(
            "INSERT OR IGNORE INTO task_tags (task_id, tag_id) VALUES (?1, ?2)",
            params![task_id, tag_id],
        )?;
    }
    one(conn, task_id)
}

/// 删除任务并级联删除子任务。
pub fn delete_task(conn: &Connection, id: i64) -> AppResult<bool> {
    let ids = collect_task_ids(conn, id)?;
    let placeholders = ids.iter().map(|_| "?").collect::<Vec<_>>().join(",");
    let changes = conn.execute(&format!("DELETE FROM tasks WHERE id IN ({placeholders})"), rusqlite::params_from_iter(ids.iter()))?;
    conn.execute(
        &format!("DELETE FROM task_tags WHERE task_id IN ({placeholders})"),
        rusqlite::params_from_iter(ids.iter()),
    )?;
    Ok(changes > 0)
}

fn collect_task_ids(conn: &Connection, root_id: i64) -> AppResult<Vec<i64>> {
    let mut ids = vec![root_id];
    let mut frontier = vec![root_id];
    while !frontier.is_empty() {
        let placeholders = frontier.iter().map(|_| "?").collect::<Vec<_>>().join(",");
        let sql = format!("SELECT id FROM tasks WHERE parent_id IN ({placeholders})");
        let children: Vec<i64> = {
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(rusqlite::params_from_iter(frontier.iter()), |r| r.get::<_, i64>(0))?;
            rows.collect::<rusqlite::Result<Vec<_>>>()?
        };
        frontier = children.into_iter().filter(|id| !ids.contains(id)).collect();
        ids.extend(frontier.iter().copied());
    }
    Ok(ids)
}

// ---------------- 统计/日历辅助 ----------------

pub fn count_tasks(conn: &Connection) -> AppResult<(i64, i64)> {
    let row = conn.query_row(
        "SELECT COUNT(*), COALESCE(SUM(CASE WHEN status = 'done' THEN 1 ELSE 0 END), 0) FROM tasks",
        [],
        |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)),
    )?;
    Ok(row)
}

pub fn tasks_in_range(conn: &Connection, start: i64, end: i64) -> AppResult<Vec<Task>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {TASK_COLUMNS} FROM tasks WHERE due_date >= ?1 AND due_date <= ?2"
    ))?;
    let rows = stmt.query_map(params![start, end], row_to_task)?;
    let mut tasks: Vec<Task> = rows.collect::<rusqlite::Result<Vec<_>>>()?;
    let tag_map = tags_of(conn, tasks.iter().map(|t| t.id).collect::<Vec<_>>().as_slice())?;
    attach_tags(&mut tasks, &tag_map);
    Ok(tasks)
}

/// 按 id 列表取任务（保持传入顺序由调用方处理）。
pub fn tasks_by_ids(conn: &Connection, ids: &[i64]) -> AppResult<Vec<Task>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let placeholders = ids.iter().map(|_| "?").collect::<Vec<_>>().join(",");
    let sql = format!("SELECT {TASK_COLUMNS} FROM tasks WHERE id IN ({placeholders})");
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(rusqlite::params_from_iter(ids.iter()), row_to_task)?;
    let mut tasks: Vec<Task> = rows.collect::<rusqlite::Result<Vec<_>>>()?;
    let tag_map = tags_of(conn, tasks.iter().map(|t| t.id).collect::<Vec<_>>().as_slice())?;
    attach_tags(&mut tasks, &tag_map);
    Ok(tasks)
}
