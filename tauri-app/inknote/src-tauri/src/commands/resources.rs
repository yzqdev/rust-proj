//! 资源/附件命令。

use serde_json::Value;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_shell::ShellExt;

use crate::error::{AppError, AppResult};
use crate::models::{LinkDoc, Resource};
use crate::repo::resources as repo;
use crate::state::AppState;

use super::{n, s, with_db};

const MAX_BYTES: usize = 50 * 1024 * 1024;

#[tauri::command]
pub fn resources_list(search: Value, state: State<'_, AppState>) -> AppResult<Vec<Resource>> {
    let search = search.as_str().map(|s| s.to_string());
    with_db(&state, |conn| repo::list_resources(conn, search.as_deref()))
}

#[tauri::command]
pub async fn resources_import_by_dialog(app: AppHandle, state: State<'_, AppState>) -> AppResult<Vec<Resource>> {
    let paths = app
        .dialog()
        .file()
        .set_title("导入资源")
        .blocking_pick_files();
    let paths: Vec<String> = paths
        .unwrap_or_default()
        .into_iter()
        .filter_map(|p| p.into_path().ok())
        .map(|p| p.to_string_lossy().to_string())
        .collect();
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    with_db(&state, |conn| repo::import_paths(conn, &state.paths.attachments_dir, &paths))
}

#[tauri::command]
pub fn resources_import_paths(paths: Value, state: State<'_, AppState>) -> AppResult<Vec<Resource>> {
    let paths: Vec<String> = paths
        .as_array()
        .ok_or_else(|| AppError::Invalid("无效的文件路径".into()))?
        .iter()
        .map(|p| {
            p.as_str()
                .ok_or_else(|| AppError::Invalid("无效的文件路径".into()))
                .map(|s| s.to_string())
        })
        .collect::<AppResult<_>>()?;
    with_db(&state, |conn| repo::import_paths(conn, &state.paths.attachments_dir, &paths))
}

#[tauri::command]
pub fn resources_save_bytes(name: Value, mime: Value, bytes: Vec<u8>, state: State<'_, AppState>) -> AppResult<Resource> {
    if bytes.is_empty() {
        return Err(AppError::Invalid("无效的文件内容".into()));
    }
    if bytes.len() > MAX_BYTES {
        return Err(AppError::Invalid("文件过大(上限 50MB)".into()));
    }
    let name = s(&name, "文件名", 150)?;
    let mime = mime.as_str().unwrap_or("").to_string();
    with_db(&state, |conn| repo::save_bytes(conn, &state.paths.attachments_dir, &name, &mime, &bytes))
}

#[tauri::command]
pub fn resources_remove(id: Value, state: State<'_, AppState>) -> AppResult<bool> {
    let id = n(&id)?;
    with_db(&state, |conn| repo::delete_resource(conn, &state.paths.attachments_dir, id))
}

#[tauri::command]
pub fn resources_open(id: Value, app: AppHandle, state: State<'_, AppState>) -> AppResult<bool> {
    let id = n(&id)?;
    let (full, _mime) = with_db(&state, |conn| repo::resolve_resource_path(conn, &state.paths.attachments_dir, id))?;
    #[allow(deprecated)]
    {
        app.shell()
            .open(full.to_string_lossy().to_string(), None)
            .map_err(|e| AppError::Invalid(format!("打开文件失败: {e}")))?;
    }
    Ok(true)
}

#[tauri::command]
pub fn resources_attach_doc(doc_id: Value, resource_id: Value, state: State<'_, AppState>) -> AppResult<bool> {
    let doc_id = n(&doc_id)?;
    let resource_id = n(&resource_id)?;
    with_db(&state, |conn| repo::attach_doc(conn, doc_id, resource_id))
}

#[tauri::command]
pub fn resources_detach_doc(doc_id: Value, resource_id: Value, state: State<'_, AppState>) -> AppResult<bool> {
    let doc_id = n(&doc_id)?;
    let resource_id = n(&resource_id)?;
    with_db(&state, |conn| repo::detach_doc(conn, doc_id, resource_id))
}

#[tauri::command]
pub fn resources_docs_of(resource_id: Value, state: State<'_, AppState>) -> AppResult<Vec<LinkDoc>> {
    let resource_id = n(&resource_id)?;
    with_db(&state, |conn| repo::docs_of_resource(conn, resource_id))
}
