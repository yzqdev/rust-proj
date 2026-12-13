use tauri::Manager;

use crate::{
    application::state::AppState,
    commands::{
        backup_database, check_game_running, get_data_paths, get_settings, list_games,
        list_play_sessions, placeholder_info, record_play_session, scan_screenshots, set_setting,
    },
};

pub mod application;
pub mod commands;
pub mod database;
pub mod errors;
pub mod models;
pub mod platform;
pub mod repositories;
pub mod services;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    crate::application::logging::init_logging();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            let state = AppState::new()?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_games,
            get_settings,
            set_setting,
            list_play_sessions,
            check_game_running,
            placeholder_info,
            get_data_paths,
            scan_screenshots,
            backup_database,
            record_play_session,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Starward Tauri Edition");
}
