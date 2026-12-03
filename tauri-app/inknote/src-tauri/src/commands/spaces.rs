//! 知识库命令。

use serde_json::Value;
use tauri::State;

use crate::error::AppResult;
use crate::models::Space;
use crate::repo::spaces as repo;
use crate::state::AppState;

use super::{n, s, with_db};

fn normalize_icon(value: &Value) -> String {
    value
        .as_str()
        .filter(|c| !c.is_empty())
        .map(|c| c.chars().take(8).collect())
        .unwrap_or_else(|| "📁".to_string())
}

#[tauri::command]
pub fn spaces_list(state: State<'_, AppState>) -> AppResult<Vec<Space>> {
    with_db(&state, |conn| repo::list_spaces(conn))
}

#[tauri::command]
pub fn spaces_create(name: Value, icon: Value, state: State<'_, AppState>) -> AppResult<Space> {
    let name = s(&name, "名称", 50)?;
    let icon = normalize_icon(&icon);
    with_db(&state, |conn| repo::create_space(conn, &name, &icon))
}

#[tauri::command]
pub fn spaces_rename(id: Value, name: Value, icon: Value, state: State<'_, AppState>) -> AppResult<bool> {
    let id = n(&id)?;
    let name = s(&name, "名称", 50)?;
    let icon = normalize_icon(&icon);
    with_db(&state, |conn| repo::rename_space(conn, id, &name, &icon))
}

#[tauri::command]
pub fn spaces_remove(id: Value, state: State<'_, AppState>) -> AppResult<bool> {
    let id = n(&id)?;
    with_db(&state, |conn| repo::remove_space(conn, id))
}
