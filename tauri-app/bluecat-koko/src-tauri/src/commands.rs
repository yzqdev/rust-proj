use crate::config::AppConfig;
use crate::models::VideoInfo;
use crate::services::{detect_platform, douyin, download, kuai_shou, AppState};
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Manager, State};

/// 解析抖音 / 快手分享链接。
#[tauri::command]
pub async fn parse_share(state: State<'_, AppState>, input: String) -> Result<VideoInfo, String> {
    let input = input.trim().to_string();
    if input.is_empty() {
        return Err("请输入分享链接".into());
    }
    match detect_platform(&input) {
        Some("douyin") => douyin::parse(&state.http, &input).await,
        Some("kuaiShou") => kuai_shou::parse(&state.http, &input).await,
        _ => Err("暂不支持该平台，目前仅支持抖音 / 快手".into()),
    }
}

/// 下载无水印视频并推送进度事件。
#[tauri::command]
pub async fn download_video(
    app: AppHandle,
    state: State<'_, AppState>,
    url: String,
    save_path: String,
    file_name: String,
    platform: String,
) -> Result<String, String> {
    download::download(&app, &state, &url, &save_path, &file_name, &platform).await
}

/// 取消当前下载。
#[tauri::command]
pub fn cancel_download(state: State<'_, AppState>) {
    state.cancel.store(true, Ordering::SeqCst);
}

/// 读取应用配置。
#[tauri::command]
pub fn get_config(app: AppHandle) -> AppConfig {
    AppConfig::load(&app)
}

/// 保存应用配置并回读磁盘结果；托盘提示文字即时同步。
#[tauri::command]
pub fn save_config(app: AppHandle, config: AppConfig) -> Result<AppConfig, String> {
    AppConfig::save(&app, &config)?;
    let saved = AppConfig::load(&app);
    if let Some(tray) = app.tray_by_id("main-tray") {
        let _ = tray.set_tooltip(Some(saved.tray_title.clone()));
    }
    Ok(saved)
}

/// 切换主窗口置顶。
#[tauri::command]
pub fn set_always_on_top(app: AppHandle, enabled: bool) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "未找到主窗口".to_string())?;
    window
        .set_always_on_top(enabled)
        .map_err(|e| format!("设置窗口置顶失败: {e}"))
}

/// 用系统文件管理器打开下载目录（走插件 Rust API，无需前端路径权限作用域）。
#[tauri::command]
pub fn open_folder(app: AppHandle, path: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    app.opener()
        .open_path(&path, None::<&str>)
        .map_err(|e| format!("打开目录失败: {e}"))
}
