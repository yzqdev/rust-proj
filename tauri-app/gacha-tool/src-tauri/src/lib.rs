//! lib.rs —— 对应 Go main.go：应用装配（窗口 / 托盘 / 单实例 / 文件拖放 /
//! gacha-local 资源协议 / 事件总线接线 / 初始化流程）。

mod ipc;
mod platform;
mod window_state;

mod services;

use serde_json::json;
use services::hub;
use services::types::LogEventPayload;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, WindowEvent,
};
use tauri_plugin_opener::OpenerExt as _;

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

fn minimize_to_tray_enabled() -> bool {
    services::config::get_config_value("Config_MinimizeToTray") != "0"
}

/// 把 services 的事件 Hub 接到 Tauri 事件总线（对应 Go wireHub）
fn wire_hub(app: &AppHandle) {
    let handle_notify = app.clone();
    let handle_wait = app.clone();
    let handle_progress = app.clone();
    let handle_log = app.clone();
    let handle_theme = app.clone();
    let handle_url = app.clone();
    let handle_path = app.clone();
    let handle_quit = app.clone();
    hub::set_hub(hub::Hub {
        notify: Box::new(move |p| {
            let _ = handle_notify.emit("event:notification", &p);
        }),
        wait: Box::new(move |p| {
            let _ = handle_wait.emit("event:wait", &p);
        }),
        progress: Box::new(move |p| {
            let _ = handle_progress.emit("event:progress", &p);
        }),
        log_line: Box::new(move |level, message, stamp| {
            let _ = handle_log.emit(
                "event:log",
                &LogEventPayload {
                    level: level.to_string(),
                    message: message.to_string(),
                    time: stamp.to_string(),
                },
            );
        }),
        theme_changed: Box::new(move |theme| {
            let _ = handle_theme.emit("event:theme", json!({ "theme": theme }));
        }),
        system_notify: Box::new(|_title, _body| true),
        open_url: Box::new(move |url| {
            // opener 支持 http/https 与自定义 scheme（ms-settings: 等）；
            // 失败时退回 cmd start，保证原版"打开系统字体设置"等行为可用。
            let res = handle_url.opener().open_url(url.to_string(), None::<&str>);
            if res.is_err() {
                let _ = std::process::Command::new("cmd")
                    .args(["/c", "start", "", url])
                    .spawn();
            }
        }),
        open_path: Box::new(move |path| {
            let _ = handle_path.opener().open_path(path.to_string(), None::<&str>);
        }),
        quit: Box::new(move || {
            handle_quit.exit(0);
        }),
    });
}

fn show_main(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        if win.is_minimized().unwrap_or(false) {
            let _ = win.unminimize();
        }
        let _ = win.show();
        let _ = win.set_focus();
    }
}

fn toggle_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        if win.is_visible().unwrap_or(false) {
            let _ = win.hide();
        } else {
            if win.is_minimized().unwrap_or(false) {
                let _ = win.unminimize();
            }
            let _ = win.show();
            let _ = win.set_focus();
        }
    }
}

/// 系统托盘（对应 Go createTray）
fn create_tray(app: &AppHandle) -> tauri::Result<()> {
    let toggle = MenuItem::with_id(app, "tray-toggle", "显示 / 隐藏窗口", true, None::<&str>)?;
    let reshow = MenuItem::with_id(app, "tray-reshow", "重新显示主界面", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "tray-quit", "退出 GachaTool", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&toggle, &reshow, &quit])?;

    let mut builder = TrayIconBuilder::with_id("main-tray")
        .menu(&menu)
        .tooltip("GachaTool")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "tray-toggle" => toggle_main_window(app),
            "tray-reshow" => show_main(app),
            "tray-quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                toggle_main_window(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

// ---------------- gacha-local 资源协议 ----------------

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if let Some(h) = bytes.get(i + 1..i + 3) {
                if let Ok(v) = u8::from_str_radix(&String::from_utf8_lossy(h), 16) {
                    out.push(v);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn mime_for(path: &std::path::Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase()
        .as_str()
    {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "json" => "application/json",
        "mp4" => "video/mp4",
        "txt" | "log" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn serve_gacha_local(
    request: tauri::http::Request<Vec<u8>>,
) -> tauri::http::Response<std::borrow::Cow<'static, [u8]>> {
    use std::borrow::Cow;
    let raw_path = request.uri().path().trim_start_matches('/').to_string();
    let rel = percent_decode(&raw_path);
    let root = services::paths::data_root();
    let target = root.join(&rel);
    // 防目录穿越（Go 版由 http.ServeFile 兜底，这里显式拒绝）
    if rel.split(['/', '\\']).any(|seg| seg == "..") || !services::paths::is_within_data_root(&target) {
        return tauri::http::Response::builder()
            .status(403)
            .body(Cow::Borrowed(b"forbidden" as &[u8]))
            .unwrap();
    }
    match std::fs::read(&target) {
        Ok(data) => tauri::http::Response::builder()
            .status(200)
            .header("Content-Type", mime_for(&target))
            .header("Access-Control-Allow-Origin", "*")
            .body(Cow::Owned(data))
            .unwrap(),
        Err(_) => tauri::http::Response::builder()
            .status(404)
            .body(Cow::Borrowed(b"not found" as &[u8]))
            .unwrap(),
    }
}

#[tauri::command]
async fn ipc_invoke(
    app: AppHandle,
    channel: String,
    payload: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    // 与 Go 版一致：业务分发在线程池执行，避免阻塞主线程与异步运行时
    tauri::async_runtime::spawn_blocking(move || {
        ipc::dispatch(&app, &channel, &payload.unwrap_or(serde_json::Value::Null))
    })
    .await
    .map_err(|e| format!("任务执行失败: {e}"))?
}

pub fn run() {
    tauri::Builder::default()
        // 单实例必须最先注册（对应 Go SingleInstance UniqueID: com.gachatool.wails）
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main(app);
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![ipc_invoke])
        .register_uri_scheme_protocol("gacha-local", |_ctx, request| serve_gacha_local(request))
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            match event {
                // 原生关闭（Alt+F4 / 任务栏关闭）：保存状态 → 最小化到托盘或退出
                WindowEvent::CloseRequested { api, .. } => {
                    window_state::save_window_state(window);
                    if minimize_to_tray_enabled() {
                        api.prevent_close();
                        let _ = window.hide();
                    }
                }
                // 文件拖放（对应 Go WindowFilesDropped → event:fileDrop）
                WindowEvent::DragDrop(drop_event) => {
                    if let tauri::DragDropEvent::Drop { paths, .. } = drop_event {
                        let files: Vec<String> = paths
                            .iter()
                            .map(|p| p.to_string_lossy().into_owned())
                            .collect();
                        if !files.is_empty() {
                            let _ = window.emit("event:fileDrop", &files);
                        }
                    }
                }
                _ => {}
            }
        })
        .setup(|app| {
            let handle = app.handle().clone();
            wire_hub(&handle);

            services::paths::ensure_directories();
            services::database::init_database();
            let theme: i64 = services::config::get_config_value("Config_DayNight")
                .parse()
                .unwrap_or(services::constants::THEME_DARK);
            services::config::apply_theme(theme);

            // 无边框主窗口：隐藏创建 → 恢复状态 → 显示
            let win = tauri::WebviewWindowBuilder::new(
                app,
                "main",
                tauri::WebviewUrl::default(),
            )
            .title("GachaTool")
            .inner_size(1360.0, 820.0)
            .min_inner_size(1024.0, 640.0)
            .decorations(false)
            .visible(false)
            .background_color(tauri::window::Color(16, 18, 22, 255))
            .build()?;

            window_state::apply_window_state(&win);
            let _ = win.show();

            if minimize_to_tray_enabled() {
                create_tray(app.handle())?;
            }

            crate::log_infof!("app", "GachaTool 启动完成 v{APP_VERSION} (Tauri)");
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
