//! 应用级命令：版本信息、退出、缩放、打开数据目录。

use serde_json::Value;
use tauri::{AppHandle, Manager};
use tauri_plugin_shell::ShellExt;

use crate::error::{AppError, AppResult};
use crate::models::VersionsInfo;
use crate::state::AppState;

#[tauri::command]
pub fn app_versions(app: AppHandle) -> AppResult<VersionsInfo> {
    let webview = wry::webview_version().unwrap_or_default();
    Ok(VersionsInfo {
        app: app.package_info().version.to_string(),
        tauri: tauri::VERSION.to_string(),
        webview,
        rust: rustc_version::version().map(|v| v.to_string()).unwrap_or_default(),
    })
}

#[tauri::command]
pub fn app_open_data_folder(app: AppHandle) -> AppResult<bool> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Invalid(format!("无法定位数据目录: {e}")))?;
    #[allow(deprecated)]
    {
        app.shell()
            .open(dir.to_string_lossy().to_string(), None)
            .map_err(|e| AppError::Invalid(format!("打开目录失败: {e}")))?;
    }
    Ok(true)
}

#[tauri::command]
pub fn app_quit(app: AppHandle) -> AppResult<bool> {
    app.exit(0);
    Ok(true)
}

#[tauri::command]
pub fn app_set_zoom_factor(factor: Value, app: AppHandle) -> AppResult<bool> {
    let f = factor.as_f64().ok_or_else(|| AppError::Invalid("无效的缩放系数".into()))?;
    if !f.is_finite() || f < 0.5 || f > 2.0 {
        return Err(AppError::Invalid("无效的缩放系数".into()));
    }
    if let Some(state) = app.try_state::<AppState>() {
        *state.zoom.lock().unwrap_or_else(|e| e.into_inner()) = f;
    }
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.set_zoom(f);
    }
    Ok(true)
}
