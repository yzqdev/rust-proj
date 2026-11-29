//! window_state.rs —— 对应 Go main.go 的窗口状态持久化。
//! 与 Electron 版 window-state.json 格式一致：{x,y,width,height,maximized}。
//! 坐标/尺寸使用物理像素（与 Wails Position()/Size() 口径一致）。

use serde::{Deserialize, Serialize};
use tauri::Window;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WindowState {
    #[serde(default)]
    pub x: Option<i32>,
    #[serde(default)]
    pub y: Option<i32>,
    #[serde(default)]
    pub width: i32,
    #[serde(default)]
    pub height: i32,
    #[serde(default)]
    pub maximized: bool,
}

pub fn window_state_path() -> std::path::PathBuf {
    crate::services::paths::data_root().join("window-state.json")
}

pub fn load_window_state() -> Option<WindowState> {
    let data = std::fs::read(window_state_path()).ok()?;
    serde_json::from_slice(&data).ok()
}

pub fn save_window_state(win: &Window) {
    let pos = win.outer_position().ok();
    let size = win.outer_size().ok();
    let state = WindowState {
        x: pos.as_ref().map(|p| p.x),
        y: pos.as_ref().map(|p| p.y),
        width: size.as_ref().map(|s| s.width).unwrap_or(0) as i32,
        height: size.as_ref().map(|s| s.height).unwrap_or(0) as i32,
        maximized: win.is_maximized().unwrap_or(false),
    };
    if let Ok(data) = serde_json::to_vec(&state) {
        let _ = std::fs::write(window_state_path(), data);
    }
}

/// 把已保存状态应用到窗口（隐藏创建后、显示前调用，避免闪烁）
pub fn apply_window_state(win: &tauri::WebviewWindow) {
    if let Some(state) = load_window_state() {
        if state.width > 400 && state.height > 300 {
            let _ = win.set_size(tauri::PhysicalSize::new(state.width.max(1) as u32, state.height.max(1) as u32));
        }
        if let (Some(x), Some(y)) = (state.x, state.y) {
            let _ = win.set_position(tauri::PhysicalPosition::new(x, y));
        }
        if state.maximized {
            let _ = win.maximize();
        }
    }
}
