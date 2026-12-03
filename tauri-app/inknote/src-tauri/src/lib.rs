//! InkNote — Tauri 2 应用入口库。
//!
//! 职责：初始化数据库、恢复窗口、注册菜单/托盘/inkres 协议、挂载命令。

pub mod commands;
pub mod db;
pub mod error;
pub mod models;
pub mod repo;
pub mod service;
pub mod state;

use std::borrow::Cow;
use std::sync::Mutex;

use rusqlite::OptionalExtension;
use tauri::menu::{Menu, MenuItem, MenuItemBuilder, SubmenuBuilder};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

use crate::models::WindowBounds;
use crate::service::settings;
use crate::state::{AppPaths, AppState};

const MENU_ACTION_EVENT: &str = "menu:action";

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .map_err(|e| format!("无法定位应用数据目录: {e}"))?;
            let paths = AppPaths::new(data_dir).map_err(|e| format!("创建数据目录失败: {e}"))?;

            let mut conn = db::open(&paths.db_path).map_err(|e| format!("打开数据库失败: {e}"))?;
            db::init(&mut conn).map_err(|e| format!("数据库迁移失败: {e}"))?;
            db::ensure_default_space(&conn).map_err(|e| format!("初始化知识库失败: {e}"))?;

            let app_settings = settings::read_settings(&paths.settings_path);
            app.manage(AppState {
                db: Mutex::new(conn),
                paths,
                settings: Mutex::new(app_settings),
                zoom: Mutex::new(1.0),
            });

            let app_handle = app.handle();
            let window = app_handle
                .get_webview_window("main")
                .ok_or("主窗口未创建")?;
            apply_window_bounds(&window);
            setup_window_close(&window);
            window.show().map_err(|e| format!("显示窗口失败: {e}"))?;

            setup_menu(app_handle)?;
            setup_tray(app_handle)?;
            Ok(())
        })
        .on_menu_event(|app, event| {
            match event.id().as_ref() {
                // 前端动作：emit 事件
                "new-doc" | "new-task" | "search" | "export" | "import" | "about" | "settings" => {
                    let _ = app.emit_to("main", MENU_ACTION_EVENT, event.id().as_ref());
                }
                "quit" => app.exit(0),
                "reload" => {
                    if let Some(win) = app.get_webview_window("main") {
                        let _ = win.reload();
                    }
                }
                "devtools" => {
                    if let Some(win) = app.get_webview_window("main") {
                        win.open_devtools();
                    }
                }
                "reset-zoom" => set_zoom(app, 1.0),
                "zoom-in" => set_zoom(app, 1.1),
                "zoom-out" => set_zoom(app, 0.9),
                "fullscreen" => {
                    if let Some(win) = app.get_webview_window("main") {
                        let _ = win.set_fullscreen(!win.is_fullscreen().unwrap_or(false));
                    }
                }
                "undo" => eval_edit(app, "document.execCommand('undo')"),
                "redo" => eval_edit(app, "document.execCommand('redo')"),
                "cut" => eval_edit(app, "document.execCommand('cut')"),
                "copy" => eval_edit(app, "document.execCommand('copy')"),
                "paste" => eval_edit(app, "document.execCommand('paste')"),
                "select-all" => eval_edit(app, "document.execCommand('selectAll')"),
                _ => {}
            }
        })
        .register_uri_scheme_protocol("inkres", inkres_protocol_handler)
        .invoke_handler(tauri::generate_handler![
            commands::spaces::spaces_list,
            commands::spaces::spaces_create,
            commands::spaces::spaces_rename,
            commands::spaces::spaces_remove,
            commands::folders::folders_tree,
            commands::folders::folders_create,
            commands::folders::folders_rename,
            commands::folders::folders_move,
            commands::folders::folders_remove,
            commands::docs::docs_list,
            commands::docs::docs_get,
            commands::docs::docs_create,
            commands::docs::docs_save,
            commands::docs::docs_move,
            commands::docs::docs_set_favorite,
            commands::docs::docs_set_pinned,
            commands::docs::docs_remove,
            commands::docs::docs_versions,
            commands::docs::docs_restore_version,
            commands::docs::docs_set_tags,
            commands::docs::docs_resolve_by_title,
            commands::tags::tags_list,
            commands::tags::tags_create,
            commands::tags::tags_rename,
            commands::tags::tags_remove,
            commands::tasks::tasks_list,
            commands::tasks::tasks_create,
            commands::tasks::tasks_update,
            commands::tasks::tasks_set_status,
            commands::tasks::tasks_set_tags,
            commands::tasks::tasks_remove,
            commands::resources::resources_list,
            commands::resources::resources_import_by_dialog,
            commands::resources::resources_import_paths,
            commands::resources::resources_save_bytes,
            commands::resources::resources_remove,
            commands::resources::resources_open,
            commands::resources::resources_attach_doc,
            commands::resources::resources_detach_doc,
            commands::resources::resources_docs_of,
            commands::search::search_global,
            commands::search::search_history,
            commands::search::search_add_history,
            commands::search::search_clear_history,
            commands::search::dashboard_get,
            commands::search::calendar_range,
            commands::backup::backup_create,
            commands::backup::backup_list,
            commands::backup::backup_remove,
            commands::backup::backup_restore,
            commands::backup::storage_stats,
            commands::data::data_export_json,
            commands::data::data_import_json,
            commands::settings::settings_get,
            commands::settings::settings_set,
            commands::settings::settings_save_window_bounds,
            commands::app::app_versions,
            commands::app::app_open_data_folder,
            commands::app::app_quit,
            commands::app::app_set_zoom_factor,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// 启动时按设置恢复窗口尺寸、位置与最大化状态。
fn apply_window_bounds(window: &WebviewWindow) {
    let Some(state) = window.app_handle().try_state::<AppState>() else {
        return;
    };
    let settings = state.settings.lock().unwrap_or_else(|e| e.into_inner());
    let Some(bounds) = settings.window_bounds.as_ref() else {
        return;
    };
    if bounds.width > 0 && bounds.height > 0 {
        let _ = window.set_size(tauri::LogicalSize::new(bounds.width as f64, bounds.height as f64));
    }
    if let (Some(x), Some(y)) = (bounds.x, bounds.y) {
        let _ = window.set_position(tauri::Position::Logical(tauri::LogicalPosition::<f64>::new(x as f64, y as f64)));
    }
    if bounds.is_maximized {
        let _ = window.maximize();
    }
}

/// 关闭按钮：保存窗口边界；开启最小化到托盘时隐藏窗口而非退出。
fn setup_window_close(window: &WebviewWindow) {
    let app_handle = window.app_handle().clone();
    window.on_window_event(move |event| {
        if let tauri::WindowEvent::CloseRequested { api, .. } = event {
            let Some(state) = app_handle.try_state::<AppState>() else {
                return;
            };
            let settings = state.settings.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(win) = app_handle.get_webview_window("main") {
                let scale = win.scale_factor().unwrap_or(1.0);
                let pos = win.outer_position().ok().map(|p| p.to_logical::<f64>(scale));
                let size = win.inner_size().ok();
                let bounds = WindowBounds {
                    x: pos.map(|p| p.x as i64),
                    y: pos.map(|p| p.y as i64),
                    width: size.map(|s| s.width as i64).unwrap_or(0),
                    height: size.map(|s| s.height as i64).unwrap_or(0),
                    is_maximized: win.is_maximized().unwrap_or(false),
                };
                let _ = settings::save_window_bounds(&state.paths.settings_path, &settings, &bounds);
                if settings.minimize_to_tray {
                    api.prevent_close();
                    let _ = win.hide();
                }
            }
        }
    });
}

/// 原生菜单：快捷键触发的动作通过全局 on_menu_event 分发（见 run()）。
fn setup_menu(app: &AppHandle) -> tauri::Result<()> {
    let item = |id: &str, label: &str, accelerator: Option<&str>| -> tauri::Result<MenuItem<tauri::Wry>> {
        let mut builder = MenuItemBuilder::with_id(id, label);
        if let Some(acc) = accelerator {
            builder = builder.accelerator(acc);
        }
        builder.build(app)
    };

    let new_doc = item("new-doc", "新建笔记", Some("CmdOrCtrl+N"))?;
    let new_task = item("new-task", "新建任务", Some("CmdOrCtrl+T"))?;
    let search = item("search", "全局搜索", Some("CmdOrCtrl+K"))?;
    let export = item("export", "导出数据(JSON)", Some("CmdOrCtrl+Shift+E"))?;
    let import = item("import", "导入数据(JSON)", Some("CmdOrCtrl+Shift+I"))?;
    let quit = item("quit", "退出", None)?;
    let file = SubmenuBuilder::new(app, "文件")
        .item(&new_doc)
        .item(&new_task)
        .separator()
        .item(&search)
        .separator()
        .item(&export)
        .item(&import)
        .separator()
        .item(&quit)
        .build()?;

    let edit = SubmenuBuilder::new(app, "编辑")
        .item(&item("undo", "撤销", None)?)
        .item(&item("redo", "重做", None)?)
        .separator()
        .item(&item("cut", "剪切", None)?)
        .item(&item("copy", "复制", None)?)
        .item(&item("paste", "粘贴", None)?)
        .separator()
        .item(&item("select-all", "全选", None)?)
        .build()?;

    let view = SubmenuBuilder::new(app, "视图")
        .item(&item("reload", "重新加载", None)?)
        .item(&item("devtools", "开发者工具", None)?)
        .separator()
        .item(&item("reset-zoom", "重置缩放", None)?)
        .item(&item("zoom-in", "放大", None)?)
        .item(&item("zoom-out", "缩小", None)?)
        .separator()
        .item(&item("fullscreen", "全屏", None)?)
        .build()?;

    let about = item("about", "关于 InkNote", Some("CmdOrCtrl+Shift+A"))?;
    let open_settings = item("settings", "设置", Some("CmdOrCtrl+,"))?;
    let help = SubmenuBuilder::new(app, "帮助")
        .item(&about)
        .item(&open_settings)
        .build()?;

    let menu = Menu::with_items(app, &[&file, &edit, &view, &help])?;
    app.set_menu(menu)?;
    Ok(())
}

/// 在主窗口 WebView 中执行 JS。
fn eval_edit(app: &AppHandle, js: &'static str) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.eval(js);
    }
}

/// 按倍率调整缩放（基于当前缩放，维护在 AppState 中）。
fn set_zoom(app: &AppHandle, factor: f64) {
    if let Some(state) = app.try_state::<AppState>() {
        let mut zoom = state.zoom.lock().unwrap_or_else(|e| e.into_inner());
        *zoom = (*zoom * factor).clamp(0.5, 2.0);
        if let Some(win) = app.get_webview_window("main") {
            let _ = win.set_zoom(*zoom);
        }
    }
}

/// 系统托盘：左键切换窗口，右键菜单显示/隐藏与退出。
fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let toggle = MenuItem::with_id(app, "toggle", "显示 / 隐藏窗口", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&toggle, &quit])?;

    let app_handle = app.clone();
    let mut builder = TrayIconBuilder::new()
        .tooltip("InkNote — 个人知识工作空间")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "toggle" => toggle_window(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(move |_tray, event| {
            if matches!(event, tauri::tray::TrayIconEvent::Click { .. }) {
                toggle_window(&app_handle);
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

/// 切换主窗口显示 / 隐藏。
fn toggle_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        if win.is_visible().unwrap_or(false) {
            let _ = win.hide();
        } else {
            let _ = win.show();
            let _ = win.set_focus();
        }
    }
}

/// inkres://res/<id> 协议：按资源 id 读取附件文件（必须在窗口加载前注册）。
fn inkres_protocol_handler(
    ctx: tauri::UriSchemeContext<'_, tauri::Wry>,
    request: tauri::http::Request<Vec<u8>>,
) -> tauri::http::Response<Cow<'static, [u8]>> {
    let pathname = request.uri().path().to_string();
    let id = pathname.strip_prefix("/res/").and_then(|s| s.parse::<i64>().ok());

    let not_found = || {
        tauri::http::Response::builder()
            .status(tauri::http::StatusCode::NOT_FOUND)
            .body(Cow::Borrowed(&[] as &[u8]))
            .unwrap()
    };

    let Some(id) = id else {
        return not_found();
    };

    let result = (|| -> crate::error::AppResult<Option<std::path::PathBuf>> {
        let Some(state) = ctx.app_handle().try_state::<AppState>() else {
            return Ok(None);
        };
        let conn = state.db.lock().unwrap_or_else(|e| e.into_inner());
        let rel = conn
            .query_row("SELECT rel_path FROM resources WHERE id = ?1", rusqlite::params![id], |r| {
                r.get::<_, String>(0)
            })
            .optional()?;
        match rel {
            Some(rel) => Ok(Some(repo::resources::absolute_path(&state.paths.attachments_dir, &rel)?)),
            None => Ok(None),
        }
    })();

    match result {
        Ok(Some(full)) if full.exists() => {
            let bytes = std::fs::read(&full).unwrap_or_default();
            let mime = repo::resources::guess_mime(
                full.extension().and_then(|e| e.to_str()).unwrap_or(""),
            );
            tauri::http::Response::builder()
                .status(tauri::http::StatusCode::OK)
                .header(tauri::http::header::CONTENT_TYPE, mime)
                .body(Cow::Owned(bytes))
                .unwrap()
        }
        _ => not_found(),
    }
}
