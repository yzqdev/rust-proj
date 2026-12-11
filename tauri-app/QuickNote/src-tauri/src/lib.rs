#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod db;
mod expr;
mod models;
mod search;
mod system;
mod textproc;

use commands::AppState;
use std::sync::{Arc, Mutex};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder};
use tauri::menu::{Menu, MenuItem};
use tauri::{Emitter, Manager};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            let conn = db::open()?;
            let settings = db::load_settings(&conn)?;
            let data = db::load_notes(&conn)?;
            let reminders = search::refresh_reminders(&data.pages, &[]);
            let mods = settings.hotkey_mods;
            let key = settings.hotkey_key;

            let state = AppState {
                settings: Mutex::new(settings.clone()),
                reminders: Mutex::new(reminders),
                hotkey_tid: Mutex::new(None),
                corner_busy: Arc::new(Mutex::new(false)),
            };
            app.manage(state);

            // 托盘
            let show_i = MenuItem::with_id(app, "show", "显示/隐藏", true, None::<&str>)?;
            let new_i = MenuItem::with_id(app, "new", "新建页面", true, None::<&str>)?;
            let exit_i = MenuItem::with_id(app, "exit", "退出", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_i, &new_i, &exit_i])?;
            let icon = app.default_window_icon().cloned();
            let mut tray = TrayIconBuilder::new()
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "show" => {
                        if let Some(w) = app.get_webview_window("main") {
                            if w.is_visible().unwrap_or(false) { let _ = w.hide(); }
                            else { let _ = w.show(); let _ = w.set_focus(); }
                        }
                    }
                    "new" => { let _ = app.emit("tray-new-page", ()); }
                    "exit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let tauri::tray::TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                        let app = tray.app_handle();
                        if let Some(w) = app.get_webview_window("main") {
                            if w.is_visible().unwrap_or(false) { let _ = w.hide(); }
                            else { let _ = w.show(); let _ = w.set_focus(); }
                        }
                    }
                });
            if let Some(icon) = icon { tray = tray.icon(icon); }
            tray.build(app)?;

            // 全局热键
            let app_handle = app.handle().clone();
            let state = app.state::<AppState>();
            if let Err(e) = commands::start_hotkey(&app_handle, mods, key, &state) {
                eprintln!("注册全局热键失败: {e}");
            }

            // 定时轮询：提醒到期与鼠标角触发
            let app_handle = app.handle().clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(std::time::Duration::from_secs(2));
                let state = app_handle.state::<AppState>();
                let due = search::due_reminders(&state.reminders.lock().unwrap());
                if !due.is_empty() {
                    let done: Vec<_> = due
                        .iter()
                        .map(|e| (e.page_id.clone(), e.time.clone(), e.text.clone()))
                        .collect();
                    {
                        let mut reminders = state.reminders.lock().unwrap();
                        for e in reminders.iter_mut() {
                            if done.iter().any(|(id, t, x)| &e.page_id == id && &e.time == t && &e.text == x) {
                                e.triggered = true;
                            }
                        }
                    }
                    let _ = app_handle.emit("reminder-triggered", done);
                }

                let cfg = state.settings.lock().unwrap().clone();
                if cfg.trigger_corner {
                    let busy = state.corner_busy.clone();
                    if system::in_corner(&cfg.trigger_corner_position, cfg.trigger_corner_sensitivity, 0) {
                        let mut b = busy.lock().unwrap();
                        if !*b {
                            *b = true;
                            let _ = app_handle.emit("corner-triggered", ());
                        }
                    } else {
                        *busy.lock().unwrap() = false;
                    }
                }
            });

            // 剪贴板轮询（Rust 侧，避免前端定时器与焦点冲突）
            let app_handle = app.handle().clone();
            std::thread::spawn(move || {
                let mut baseline = String::new();
                loop {
                    std::thread::sleep(std::time::Duration::from_millis(700));
                    let state = app_handle.state::<AppState>();
                    let cfg = state.settings.lock().unwrap().clone();
                    if !cfg.clipboard_collect { continue; }
                    use tauri_plugin_clipboard_manager::ClipboardExt;
                    let text = app_handle.clipboard().read_text().unwrap_or_default();
                    if text.trim().is_empty() || text == baseline { continue; }
                    baseline = text.clone();
                    let _ = app_handle.emit("clipboard-new-text", text);
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::load_data,
            commands::save_data,
            commands::load_settings,
            commands::save_settings,
            commands::export_all,
            commands::search_pages,
            commands::evaluate,
            commands::process_text,
            commands::upcoming_reminders,
            commands::insert_reminder_text,
            commands::set_autostart,
            commands::set_global_hotkey,
            commands::stop_hotkey,
            commands::app_data_dir,
            commands::exit_app,
            commands::toggle_window,
            commands::show_window,
            commands::hide_window,
            commands::set_window_opacity,
            commands::corner_enabled,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
