mod arp;
mod commands;
mod discovery;
mod error;
mod exporters;
mod feeders;
mod mac_vendor;
mod models;
mod network;
mod pinger;
mod ports;
mod scanner;
mod services;
mod storage;

use scanner::ScanManager;
use storage::Database;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("netscope=info")),
        )
        .try_init();
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let db = Database::open()?;
            app.manage(ScanManager::new(app.handle().clone()));
            app.manage(db);
            tracing::info!("NetScope 初始化完成，数据目录: {}", mac_vendor::directories_base()?.display());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_interfaces,
            commands::is_admin,
            commands::app_data_dir,
            commands::read_target_file,
            commands::analyze_target,
            commands::parse_ports,
            commands::port_presets,
            commands::scan_start,
            commands::scan_pause,
            commands::scan_resume,
            commands::scan_cancel,
            commands::scan_status,
            commands::scan_devices,
            commands::latest_task,
            commands::scan_ports,
            commands::get_settings,
            commands::save_settings,
            commands::list_history,
            commands::get_history,
            commands::history_devices,
            commands::delete_history,
            commands::compare_history,
            commands::save_scan_history,
            commands::set_favorite,
            commands::list_favorites,
            commands::set_note,
            commands::get_note,
            commands::save_template,
            commands::list_templates,
            commands::delete_template,
            commands::import_oui,
            commands::export_devices,
            commands::export_fields,
        ])
        .run(tauri::generate_context!())
        .expect("NetScope 启动失败");
}
