//! 前端可调用的 Tauri Command。命令只做参数接收与转发，业务逻辑位于 termlauncher-core。

use tauri::State;
use termlauncher_core::errors::AppError;
use termlauncher_core::models::{
    ConfigValidationReport, LaunchResult, LogEntry, RuntimeInfo, ValidationReport, WorkspaceConfig,
    WorkspaceDefinition,
};
use termlauncher_core::terminal::TerminalAvailability;

use crate::state::AppState;

#[tauri::command]
pub async fn get_runtime_info(state: State<'_, AppState>) -> Result<RuntimeInfo, AppError> {
    Ok(state.runtime_info())
}

#[tauri::command]
pub async fn check_terminal_availability(
    state: State<'_, AppState>,
    executable: Option<String>,
) -> Result<TerminalAvailability, AppError> {
    Ok(state.service.check_availability(executable.as_deref()))
}

#[tauri::command]
pub async fn get_config(state: State<'_, AppState>) -> Result<WorkspaceConfig, AppError> {
    state.service.get_config()
}

#[tauri::command]
pub async fn get_workspaces(
    state: State<'_, AppState>,
) -> Result<Vec<WorkspaceDefinition>, AppError> {
    state.service.get_workspaces()
}

#[tauri::command]
pub async fn save_config(
    state: State<'_, AppState>,
    config: WorkspaceConfig,
) -> Result<(), AppError> {
    let service = state.service.clone();
    tauri::async_runtime::spawn_blocking(move || service.save_config(&config))
        .await
        .map_err(|error| AppError::ConfigSave(format!("保存任务执行失败：{error}")))?
}

#[tauri::command]
pub async fn validate_workspace(
    state: State<'_, AppState>,
    workspace: WorkspaceDefinition,
) -> Result<ValidationReport, AppError> {
    Ok(state.service.validate_workspace(&workspace))
}

#[tauri::command]
pub async fn validate_config(
    state: State<'_, AppState>,
) -> Result<ConfigValidationReport, AppError> {
    let service = state.service.clone();
    tauri::async_runtime::spawn_blocking(move || service.validate_current_config())
        .await
        .map_err(|error| AppError::Launch(format!("校验任务执行失败：{error}")))?
}

#[tauri::command]
pub async fn start_workspaces(
    state: State<'_, AppState>,
    ids: Vec<String>,
    force: bool,
) -> Result<LaunchResult, AppError> {
    let service = state.service.clone();
    tauri::async_runtime::spawn_blocking(move || service.start_workspaces(&ids, force))
        .await
        .map_err(|error| AppError::Launch(format!("启动任务执行失败：{error}")))?
}

#[tauri::command]
pub async fn start_all_enabled(
    state: State<'_, AppState>,
    force: bool,
) -> Result<LaunchResult, AppError> {
    let service = state.service.clone();
    tauri::async_runtime::spawn_blocking(move || service.start_all_enabled(force))
        .await
        .map_err(|error| AppError::Launch(format!("启动任务执行失败：{error}")))?
}

#[tauri::command]
pub async fn export_config(
    state: State<'_, AppState>,
    target_path: String,
) -> Result<(), AppError> {
    let service = state.service.clone();
    tauri::async_runtime::spawn_blocking(move || service.export_config(&target_path))
        .await
        .map_err(|error| AppError::ConfigSave(format!("导出任务执行失败：{error}")))?
}

#[tauri::command]
pub async fn import_config(
    state: State<'_, AppState>,
    source_path: String,
) -> Result<WorkspaceConfig, AppError> {
    let service = state.service.clone();
    tauri::async_runtime::spawn_blocking(move || service.import_config(&source_path))
        .await
        .map_err(|error| AppError::ConfigSave(format!("导入任务执行失败：{error}")))?
}

#[tauri::command]
pub async fn open_directory(state: State<'_, AppState>, path: String) -> Result<(), AppError> {
    state.service.open_directory(&path)
}

#[tauri::command]
pub async fn get_logs(state: State<'_, AppState>) -> Result<Vec<LogEntry>, AppError> {
    Ok(state.logger.entries())
}

#[tauri::command]
pub async fn clear_logs(state: State<'_, AppState>) -> Result<(), AppError> {
    state.logger.clear();
    Ok(())
}
