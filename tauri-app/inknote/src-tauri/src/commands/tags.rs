//! 标签命令。

use serde_json::Value;
use tauri::State;

use crate::error::AppResult;
use crate::models::TagInfo;
use crate::repo::tags as repo;
use crate::state::AppState;

use super::{n, s, with_db};

fn normalize_color(value: &Value) -> String {
    value.as_str().filter(|c| !c.is_empty()).unwrap_or("#4c6ef5").to_string()
}

#[tauri::command]
pub fn tags_list(state: State<'_, AppState>) -> AppResult<Vec<TagInfo>> {
    with_db(&state, |conn| repo::list_tags(conn))
}

#[tauri::command]
pub fn tags_create(name: Value, color: Value, state: State<'_, AppState>) -> AppResult<TagInfo> {
    let name = s(&name, "标签名", 30)?;
    let color = normalize_color(&color);
    with_db(&state, |conn| repo::create_tag(conn, &name, &color))
}

#[tauri::command]
pub fn tags_rename(id: Value, name: Value, color: Value, state: State<'_, AppState>) -> AppResult<bool> {
    let id = n(&id)?;
    let name = s(&name, "标签名", 30)?;
    let color = normalize_color(&color);
    with_db(&state, |conn| repo::rename_tag(conn, id, &name, &color))
}

#[tauri::command]
pub fn tags_remove(id: Value, state: State<'_, AppState>) -> AppResult<bool> {
    let id = n(&id)?;
    with_db(&state, |conn| repo::delete_tag(conn, id))
}
