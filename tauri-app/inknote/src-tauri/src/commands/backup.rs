//! 备份与存储统计命令。

use serde_json::Value;
use tauri::{AppHandle, State};

use crate::error::AppResult;
use crate::models::{BackupInfo, BackupResult, StorageStats};
use crate::repo::workspace as workspace_repo;
use crate::service::backup;
use crate::state::AppState;

use super::{s, with_db};

#[tauri::command]
pub fn backup_create(state: State<'_, AppState>) -> AppResult<BackupResult> {
    let name = backup::create_backup(&state.paths.db_path, &state.paths.attachments_dir, &state.paths.backups_dir)?;
    Ok(BackupResult { name })
}

#[tauri::command]
pub fn backup_list(state: State<'_, AppState>) -> AppResult<Vec<BackupInfo>> {
    backup::list_backups(&state.paths.backups_dir)
}

#[tauri::command]
pub fn backup_remove(name: Value, state: State<'_, AppState>) -> AppResult<bool> {
    let name = s(&name, "备份名", 100)?;
    backup::remove_backup(&state.paths.backups_dir, &name)
}

#[tauri::command]
pub fn backup_restore(name: Value, app: AppHandle, state: State<'_, AppState>) -> AppResult<bool> {
    let name = s(&name, "备份名", 100)?;
    let mut guard = state.db.lock().unwrap_or_else(|e| e.into_inner());
    backup::restore_backup(&app, &mut guard, &state.paths.db_path, &state.paths.attachments_dir, &state.paths.backups_dir, &name)
}

#[tauri::command]
pub fn storage_stats(state: State<'_, AppState>) -> AppResult<StorageStats> {
    with_db(&state, |conn| {
        workspace_repo::storage_stats(
            &state.paths.db_path,
            &state.paths.attachments_dir,
            &state.paths.backups_dir,
            conn,
        )
    })
}
