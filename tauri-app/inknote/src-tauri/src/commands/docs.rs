//! 文档命令。

use serde_json::Value;
use tauri::State;

use crate::error::{AppError, AppResult};
use crate::models::{Doc, DocDetail, DocSummary, DocVersion, TagInfo};
use crate::repo::docs as repo;
use crate::state::AppState;

use super::{n, on, s, with_db};

#[tauri::command]
pub fn docs_list(options: Value, state: State<'_, AppState>) -> AppResult<Vec<DocSummary>> {
    let space_id = match options.get("spaceId") {
        Some(v) if v.is_number() => Some(n(v)?),
        _ => None,
    };
    let folder_id = match options.get("folderId") {
        None => None,
        Some(Value::Null) => Some(None),
        Some(v) => Some(Some(n(v)?)),
    };
    let favorite = options.get("favorite").and_then(|v| v.as_bool()).unwrap_or(false);
    let search = options.get("search").and_then(|v| v.as_str()).map(|s| s.to_string());

    with_db(&state, |conn| {
        repo::list_docs(
            conn,
            &repo::ListOptions { space_id, folder_id, favorite, search },
        )
    })
}

#[tauri::command]
pub fn docs_get(id: Value, state: State<'_, AppState>) -> AppResult<DocDetail> {
    let id = n(&id)?;
    with_db(&state, |conn| {
        repo::get_doc(conn, id)?
            .ok_or_else(|| AppError::NotFound(format!("文档 #{id} 不存在")))
    })
}

#[tauri::command]
pub fn docs_create(space_id: Value, folder_id: Value, title: Option<Value>, state: State<'_, AppState>) -> AppResult<Doc> {
    let space_id = n(&space_id)?;
    let folder_id = on(&folder_id)?;
    let title = title
        .as_ref()
        .and_then(|v| v.as_str())
        .map(|t| t.trim())
        .filter(|t| !t.is_empty())
        .map(|t| t.chars().take(200).collect())
        .unwrap_or_else(|| "未命名".to_string());
    with_db(&state, |conn| repo::create_doc(conn, space_id, folder_id, &title))
}

#[tauri::command]
pub fn docs_save(id: Value, payload: Value, state: State<'_, AppState>) -> AppResult<repo::SaveDocResult> {
    let id = n(&id)?;
    let title = s(&payload.get("title").cloned().unwrap_or(Value::Null), "标题", 200)?;
    let content = payload.get("content").and_then(|v| v.as_str()).unwrap_or("").to_string();
    with_db(&state, |conn| {
        repo::save_doc(conn, id, &title, &content)?
            .ok_or_else(|| AppError::NotFound(format!("文档 #{id} 不存在")))
    })
}

#[tauri::command]
pub fn docs_move(id: Value, folder_id: Value, state: State<'_, AppState>) -> AppResult<bool> {
    let id = n(&id)?;
    let folder_id = on(&folder_id)?;
    with_db(&state, |conn| repo::move_doc(conn, id, folder_id))
}

#[tauri::command]
pub fn docs_set_favorite(id: Value, favorite: Value, state: State<'_, AppState>) -> AppResult<bool> {
    let id = n(&id)?;
    let favorite = favorite.as_bool().unwrap_or(false);
    with_db(&state, |conn| repo::set_favorite(conn, id, favorite))
}

#[tauri::command]
pub fn docs_set_pinned(id: Value, pinned: Value, state: State<'_, AppState>) -> AppResult<bool> {
    let id = n(&id)?;
    let pinned = pinned.as_bool().unwrap_or(false);
    with_db(&state, |conn| repo::set_pinned(conn, id, pinned))
}

#[tauri::command]
pub fn docs_remove(id: Value, state: State<'_, AppState>) -> AppResult<bool> {
    let id = n(&id)?;
    with_db(&state, |conn| repo::delete_doc(conn, id))
}

#[tauri::command]
pub fn docs_versions(id: Value, state: State<'_, AppState>) -> AppResult<Vec<DocVersion>> {
    let id = n(&id)?;
    with_db(&state, |conn| repo::list_versions(conn, id))
}

#[tauri::command]
pub fn docs_restore_version(doc_id: Value, version_id: Value, state: State<'_, AppState>) -> AppResult<Doc> {
    let doc_id = n(&doc_id)?;
    let version_id = n(&version_id)?;
    with_db(&state, |conn| {
        repo::restore_version(conn, doc_id, version_id)?
            .ok_or_else(|| AppError::NotFound("版本不存在".into()))
    })
}

#[tauri::command]
pub fn docs_set_tags(id: Value, tag_ids: Value, state: State<'_, AppState>) -> AppResult<Vec<TagInfo>> {
    let id = n(&id)?;
    let tag_ids: Vec<i64> = tag_ids
        .as_array()
        .ok_or_else(|| AppError::Invalid("无效的标签参数".into()))?
        .iter()
        .map(n)
        .collect::<AppResult<_>>()?;
    with_db(&state, |conn| repo::set_doc_tags(conn, id, &tag_ids))
}

#[tauri::command]
pub fn docs_resolve_by_title(title: Value, state: State<'_, AppState>) -> AppResult<Option<DocSummary>> {
    let title = s(&title, "标题", 200)?;
    with_db(&state, |conn| repo::resolve_by_title(conn, &title))
}
