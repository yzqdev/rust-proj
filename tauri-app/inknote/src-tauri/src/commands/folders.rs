//! 文件夹命令。

use serde_json::Value;
use tauri::State;

use crate::error::AppResult;
use crate::models::Folder;
use crate::repo::folders as repo;
use crate::state::AppState;

use super::{n, on, s, with_db};

#[tauri::command]
pub fn folders_tree(space_id: Value, state: State<'_, AppState>) -> AppResult<Vec<Folder>> {
    let space_id = n(&space_id)?;
    with_db(&state, |conn| repo::list_folders(conn, space_id))
}

#[tauri::command]
pub fn folders_create(space_id: Value, parent_id: Value, name: Value, state: State<'_, AppState>) -> AppResult<Folder> {
    let space_id = n(&space_id)?;
    let parent_id = on(&parent_id)?;
    let name = s(&name, "名称", 50)?;
    with_db(&state, |conn| repo::create_folder(conn, space_id, parent_id, &name))
}

#[tauri::command]
pub fn folders_rename(id: Value, name: Value, state: State<'_, AppState>) -> AppResult<bool> {
    let id = n(&id)?;
    let name = s(&name, "名称", 50)?;
    with_db(&state, |conn| repo::rename_folder(conn, id, &name))
}

#[tauri::command]
pub fn folders_move(id: Value, parent_id: Value, state: State<'_, AppState>) -> AppResult<bool> {
    let id = n(&id)?;
    let parent_id = on(&parent_id)?;
    with_db(&state, |conn| repo::move_folder(conn, id, parent_id))
}

#[tauri::command]
pub fn folders_remove(id: Value, state: State<'_, AppState>) -> AppResult<bool> {
    let id = n(&id)?;
    with_db(&state, |conn| repo::remove_folder(conn, id))
}
