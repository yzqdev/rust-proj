//! 设置命令。

use serde_json::Value;
use tauri::State;

use crate::error::AppResult;
use crate::models::AppSettings;
use crate::service::settings;
use crate::state::AppState;

use super::with_settings;

#[tauri::command]
pub fn settings_get(state: State<'_, AppState>) -> AppResult<AppSettings> {
    Ok(with_settings(&state, |s| s.clone()))
}

#[tauri::command]
pub fn settings_set(patch: Value, state: State<'_, AppState>) -> AppResult<AppSettings> {
    let next = {
        let mut guard = state.settings.lock().unwrap_or_else(|e| e.into_inner());
        let merged = settings::apply_patch(&guard, patch);
        settings::write_settings(&state.paths.settings_path, &merged)?;
        *guard = merged.clone();
        merged
    };
    Ok(next)
}

/// 窗口关闭时保存窗口边界（内部使用，也可由前端触发）。
#[tauri::command]
pub fn settings_save_window_bounds(bounds: Value, state: State<'_, AppState>) -> AppResult<AppSettings> {
    let bounds: crate::models::WindowBounds = serde_json::from_value(bounds)?;
    let mut guard = state.settings.lock().unwrap_or_else(|e| e.into_inner());
    let next = settings::save_window_bounds(&state.paths.settings_path, &guard, &bounds)?;
    *guard = next.clone();
    Ok(next)
}
