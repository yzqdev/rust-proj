use crate::expr;
use crate::models::{AppSettings, NotePage, NotesData, ReminderEntry, SearchHit};
use crate::{db, search, system, textproc};
use std::sync::{Arc, Mutex};
use tauri::{Emitter, Manager, State};

pub struct AppState {
    pub settings: Mutex<AppSettings>,
    pub reminders: Mutex<Vec<ReminderEntry>>,
    pub hotkey_tid: Mutex<Option<u32>>,
    pub corner_busy: Arc<Mutex<bool>>,
}

#[tauri::command]
pub fn load_data(state: State<'_, AppState>) -> Result<NotesData, String> {
    let conn = db::open()?;
    let mut data = db::load_notes(&conn)?;
    let settings = db::load_settings(&conn)?;
    let reminders = search::refresh_reminders(&data.pages, &[]);
    *state.settings.lock().unwrap() = settings;
    *state.reminders.lock().unwrap() = reminders;
    if data.pages.is_empty() {
        data.pages.push(new_page());
    }
    Ok(data)
}

#[tauri::command]
pub fn save_data(data: NotesData, state: State<'_, AppState>) -> Result<(), String> {
    let mut conn = db::open()?;
    db::save_notes(&mut conn, &data)?;
    let reminders = search::refresh_reminders(&data.pages, &state.reminders.lock().unwrap());
    *state.reminders.lock().unwrap() = reminders;
    Ok(())
}

#[tauri::command]
pub fn load_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    Ok(state.settings.lock().unwrap().clone())
}

#[tauri::command]
pub fn save_settings(settings: AppSettings, state: State<'_, AppState>) -> Result<(), String> {
    let conn = db::open()?;
    db::save_settings(&conn, &settings)?;
    *state.settings.lock().unwrap() = settings;
    Ok(())
}

pub fn new_page() -> NotePage {
    NotePage {
        id: uuid::Uuid::new_v4().simple().to_string(),
        title: "新页面".into(),
        content: String::new(),
        read_only: false,
        pinned: false,
        order: 0,
        updated_at: chrono::Local::now().format("%Y-%m-%dT%H:%M:%S%.3f").to_string(),
    }
}

#[tauri::command]
pub fn export_all(data: NotesData) -> String {
    let mut out = String::new();
    for p in data.pages {
        out.push_str(&format!("-------- {} --------\n{}\n\n", p.title, p.content));
    }
    out
}

#[tauri::command]
pub fn search_pages(term: String, data: NotesData) -> Vec<SearchHit> {
    search::search(&data.pages, &term)
}

#[tauri::command]
pub fn evaluate(expr: String) -> String {
    expr::evaluate_chain(&expr)
}

#[tauri::command]
pub fn process_text(text: String, op: String) -> String {
    match textproc::TextOp::from_str(&op) {
        Some(o) => textproc::process(&text, o),
        None => format!("错误: 未知操作 {op}"),
    }
}

#[tauri::command]
pub fn upcoming_reminders(state: State<'_, AppState>) -> Vec<ReminderEntry> {
    search::upcoming(&state.reminders.lock().unwrap())
}

#[tauri::command]
pub fn insert_reminder_text(minutes: i32) -> String {
    let t = chrono::Local::now() + chrono::Duration::minutes(minutes as i64);
    format!("@提醒 {} 提醒事项", t.format("%Y-%m-%d %H:%M"))
}

#[tauri::command]
pub fn set_autostart(enabled: bool) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let path = exe.to_string_lossy();
    let quoted = format!("\"{path}\"");
    system::set_autostart(enabled, &quoted)
}

pub fn start_hotkey(app: &tauri::AppHandle, mods: i32, key: i32, state: &AppState) -> Result<(), String> {
    stop_hotkey_inner(state);
    let (tx, rx) = std::sync::mpsc::channel();
    let tid = system::start_hotkey_listener(mods, key, tx)?;
    *state.hotkey_tid.lock().unwrap() = Some(tid);
    let app_handle = app.clone();
    std::thread::spawn(move || {
        while let Ok(()) = rx.recv() {
            let _ = app_handle.emit("hotkey-activated", ());
        }
    });
    Ok(())
}

#[tauri::command]
pub fn set_global_hotkey(mods: i32, key: i32, app: tauri::AppHandle, state: State<'_, AppState>) -> Result<String, String> {
    start_hotkey(&app, mods, key, &state)?;
    Ok(format!("已注册热键 (mods={mods}, key={key})"))
}

fn stop_hotkey_inner(state: &AppState) {
    if let Some(tid) = state.hotkey_tid.lock().unwrap().take() {
        system::stop_hotkey_listener(tid);
    }
}

#[tauri::command]
pub fn stop_hotkey(state: State<'_, AppState>) {
    stop_hotkey_inner(&state);
}

#[tauri::command]
pub fn app_data_dir() -> String {
    db::data_dir().to_string_lossy().into_owned()
}

#[tauri::command]
pub fn exit_app(app: tauri::AppHandle) {
    app.exit(0);
}

#[tauri::command]
pub fn toggle_window(app: tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        if w.is_visible().unwrap_or(false) {
            let _ = w.hide();
        } else {
            let _ = w.show();
            let _ = w.set_focus();
        }
    }
}

#[tauri::command]
pub fn show_window(app: tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.set_focus();
    }
}

#[tauri::command]
pub fn hide_window(app: tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.hide();
    }
}

#[tauri::command]
pub fn set_window_opacity(_app: tauri::AppHandle, _opacity: f64) -> Result<(), String> {
    // Tauri 2 不直接提供窗口透明度 API；透明度由前端 CSS 实现。
    Ok(())
}

#[tauri::command]
pub fn corner_enabled(state: State<'_, AppState>) -> bool {
    state.settings.lock().unwrap().trigger_corner
}
