//! 任务命令。

use serde_json::Value;
use tauri::State;

use crate::error::{AppError, AppResult};
use crate::models::Task;
use crate::repo::tasks::{repo_filter_from_value, UpdateTaskPatch};
use crate::repo::tasks as repo;
use crate::state::AppState;

use super::{n, on, s, with_db};

const STATUSES: [&str; 3] = ["todo", "doing", "done"];
const PRIORITIES: [i64; 4] = [0, 1, 2, 3];

fn check_status(value: &Value) -> AppResult<String> {
    let Some(s) = value.as_str() else {
        return Err(AppError::Invalid("无效的任务状态".into()));
    };
    if STATUSES.contains(&s) {
        Ok(s.to_string())
    } else {
        Err(AppError::Invalid("无效的任务状态".into()))
    }
}

fn check_priority(value: &Value, fallback: i64) -> AppResult<i64> {
    match value.as_i64() {
        Some(p) if PRIORITIES.contains(&p) => Ok(p),
        _ => Ok(fallback),
    }
}

#[tauri::command]
pub fn tasks_list(filter: Value, state: State<'_, AppState>) -> AppResult<Vec<Task>> {
    let f = repo_filter_from_value(&filter)?;
    with_db(&state, |conn| repo::list_tasks(conn, &f))
}

#[tauri::command]
pub fn tasks_create(payload: Value, state: State<'_, AppState>) -> AppResult<Task> {
    let title = s(&payload.get("title").cloned().unwrap_or(Value::Null), "任务标题", 200)?;
    let notes = payload
        .get("notes")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .chars()
        .take(10000)
        .collect::<String>();
    let priority = check_priority(payload.get("priority").unwrap_or(&Value::Null), 1)?;
    let due_date = match payload.get("dueDate") {
        None => None,
        Some(v) => on(v)?,
    };
    let parent_id = match payload.get("parentId") {
        None => None,
        Some(v) => on(v)?,
    };
    let doc_id = match payload.get("docId") {
        None => None,
        Some(v) => on(v)?,
    };
    with_db(&state, |conn| repo::create_task(conn, &title, &notes, priority, due_date, parent_id, doc_id))
}

#[tauri::command]
pub fn tasks_update(id: Value, patch: Value, state: State<'_, AppState>) -> AppResult<Task> {
    let id = n(&id)?;
    let mut p = UpdateTaskPatch::default();
    if let Some(v) = patch.get("title") {
        p.title = Some(s(v, "任务标题", 200)?);
    }
    if let Some(v) = patch.get("notes") {
        p.notes = Some(v.as_str().unwrap_or("").chars().take(10000).collect());
    }
    if let Some(v) = patch.get("priority") {
        p.priority = Some(check_priority(v, 1)?);
    }
    if let Some(v) = patch.get("dueDate") {
        p.due_date = Some(on(v)?);
    }
    if let Some(v) = patch.get("status") {
        p.status = Some(check_status(v)?);
    }
    if let Some(v) = patch.get("docId") {
        p.doc_id = Some(on(v)?);
    }
    with_db(&state, |conn| repo::update_task(conn, id, &p))
}

#[tauri::command]
pub fn tasks_set_status(id: Value, status: Value, state: State<'_, AppState>) -> AppResult<Task> {
    let id = n(&id)?;
    let status = check_status(&status)?;
    with_db(&state, |conn| repo::set_task_status(conn, id, &status))
}

#[tauri::command]
pub fn tasks_set_tags(id: Value, tag_ids: Value, state: State<'_, AppState>) -> AppResult<Task> {
    let id = n(&id)?;
    let tag_ids: Vec<i64> = tag_ids
        .as_array()
        .ok_or_else(|| AppError::Invalid("无效的标签参数".into()))?
        .iter()
        .map(n)
        .collect::<AppResult<_>>()?;
    with_db(&state, |conn| repo::set_task_tags(conn, id, &tag_ids))
}

#[tauri::command]
pub fn tasks_remove(id: Value, state: State<'_, AppState>) -> AppResult<bool> {
    let id = n(&id)?;
    with_db(&state, |conn| repo::delete_task(conn, id))
}
