//! 全局搜索、搜索历史、工作台与日历命令。

use serde_json::Value;
use tauri::State;

use crate::error::AppResult;
use crate::models::{CalendarRangeData, DashboardData, SearchResults};
use crate::repo::search as search_repo;
use crate::repo::workspace as workspace_repo;
use crate::service::history;
use crate::state::AppState;

use super::{n, s, with_db};

#[tauri::command]
pub fn search_global(query: Value, state: State<'_, AppState>) -> AppResult<SearchResults> {
    let query = s(&query, "搜索词", 100)?;
    with_db(&state, |conn| search_repo::global_search(conn, &query))
}

#[tauri::command]
pub fn search_history(state: State<'_, AppState>) -> AppResult<Vec<String>> {
    Ok(history::read_history(&state.paths.history_path))
}

#[tauri::command]
pub fn search_add_history(query: Value, state: State<'_, AppState>) -> AppResult<bool> {
    let query = s(&query, "搜索词", 100)?;
    history::add_history(&state.paths.history_path, &query)
}

#[tauri::command]
pub fn search_clear_history(state: State<'_, AppState>) -> AppResult<bool> {
    history::clear_history(&state.paths.history_path)
}

#[tauri::command]
pub fn dashboard_get(state: State<'_, AppState>) -> AppResult<DashboardData> {
    with_db(&state, |conn| workspace_repo::dashboard(conn))
}

#[tauri::command]
pub fn calendar_range(start_day: Value, end_day: Value, state: State<'_, AppState>) -> AppResult<CalendarRangeData> {
    let start_day = n(&start_day)?;
    let end_day = n(&end_day)?;
    with_db(&state, |conn| workspace_repo::calendar_range(conn, start_day, end_day))
}
