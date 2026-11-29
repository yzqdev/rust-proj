//! Tauri 应用装配：插件、状态初始化与 Command 注册。
//! 业务逻辑全部位于 `termlauncher-core`，本 crate 只负责 IPC 与事件桥接。

mod api;
mod state;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let state = state::AppState::initialize(app.handle().clone())?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            api::get_runtime_info,
            api::check_terminal_availability,
            api::get_config,
            api::get_workspaces,
            api::save_config,
            api::validate_workspace,
            api::validate_config,
            api::start_workspaces,
            api::start_all_enabled,
            api::export_config,
            api::import_config,
            api::open_directory,
            api::get_logs,
            api::clear_logs,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
