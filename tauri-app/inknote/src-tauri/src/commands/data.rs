//! JSON 全量导入导出命令（使用对话框选择文件）。

use serde_json::{json, Value};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::error::AppResult;
use crate::models::ImportResult;
use crate::service::data_io;
use crate::state::AppState;

use super::with_db;

/// 导出数据：弹出保存对话框，写出 JSON 全量数据。
#[tauri::command]
pub async fn data_export_json(app: AppHandle, state: State<'_, AppState>) -> AppResult<Value> {
    let path = app
        .dialog()
        .file()
        .set_title("导出数据")
        .add_filter("JSON", &["json"])
        .set_file_name(&format!(
            "inknote-export-{}.json",
            chrono::Local::now().format("%Y%m%d")
        ))
        .blocking_save_file();

    let Some(path) = path.and_then(|p| p.into_path().ok()) else {
        return Ok(json!({ "filePath": null }));
    };
    let payload = with_db(&state, |conn| data_io::export_payload(conn))?;
    std::fs::write(&path, serde_json::to_string_pretty(&payload)?)?;
    Ok(json!({ "filePath": path.to_string_lossy(), "payload": payload }))
}

/// 导入数据：弹出打开对话框，读取 JSON 并导入。
#[tauri::command]
pub async fn data_import_json(app: AppHandle, state: State<'_, AppState>) -> AppResult<Option<ImportResult>> {
    let paths = app
        .dialog()
        .file()
        .set_title("导入数据")
        .add_filter("JSON", &["json"])
        .blocking_pick_files();
    let Some(paths) = paths.and_then(|p| p.into_iter().map(|f| f.into_path()).collect::<Result<Vec<_>, _>>().ok()) else {
        return Ok(None);
    };
    if paths.is_empty() {
        return Ok(None);
    }
    let raw = std::fs::read_to_string(&paths[0])?;
    let result = with_db(&state, |conn| data_io::import_payload(conn, &raw))?;
    Ok(Some(result))
}
