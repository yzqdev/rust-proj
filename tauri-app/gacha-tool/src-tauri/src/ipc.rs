//! ipc.rs —— 对应 Go ipc.go + ipc_yh.go + fetch_glue.go。
//! ipc_invoke(channel, payload) 与前端 IpcContracts 声明一一对应；
//! payload 是 JSON 对象（可传 null），响应为契约声明的数据，错误以字符串返回。

use crate::services::backup;
use crate::services::config;
use crate::services::constants;
use crate::services::database;
use crate::services::gacha;
use crate::services::home;
use crate::services::hub;
use crate::services::kurosign;
use crate::services::logger;
use crate::services::paths;
use crate::services::stats;
use crate::services::tajiduo;
use crate::services::types::*;
use crate::services::updater;
use crate::services::yhdb;
use tauri_plugin_clipboard_manager::ClipboardExt as _;
use serde_json::{json, Value};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};
use tokio_util::sync::CancellationToken;

struct Args<'a> {
    payload: &'a Value,
}

impl Args<'_> {
    fn arg(&self, key: &str) -> String {
        self.payload
            .get(key)
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    }
    fn arg_bool(&self, key: &str) -> bool {
        self.payload.get(key).and_then(|v| v.as_bool()).unwrap_or(false)
    }
    fn arg_int(&self, key: &str) -> i64 {
        self.payload
            .get(key)
            .and_then(|v| v.as_f64())
            .map(|f| f as i64)
            .unwrap_or(0)
    }
    fn decode<T: serde::de::DeserializeOwned>(&self) -> Result<T, String> {
        serde_json::from_value(self.payload.clone()).map_err(|e| e.to_string())
    }
}

fn ok_null() -> Result<Value, String> {
    Ok(Value::Null)
}

fn to_json<T: serde::Serialize>(v: &T) -> Result<Value, String> {
    serde_json::to_value(v).map_err(|e| e.to_string())
}

/** gacha:fetch：进度上报 + 等待遮罩 + 完成通知（与 Go fetchWithProgress 一致） */
fn fetch_with_progress(uid: &str, force: bool) -> Result<Value, String> {
    let task_id = uid.to_string();
    let show_wait = |percent: f64, subtitle: &str| {
        hub::wait(WaitPayload {
            visible: true,
            title: Some("正在获取抽卡记录".into()),
            subtitle: Some(subtitle.to_string()),
            percent: Some(percent),
            cancellable: true,
            task_id: Some(task_id.clone()),
        });
    };
    let hide_wait = || {
        hub::wait(WaitPayload {
            visible: false,
            task_id: Some(task_id.clone()),
            ..Default::default()
        });
    };
    show_wait(0.0, uid);
    let token = CancellationToken::new();
    let result = gacha::fetch_records(
        uid,
        force,
        &|done, total| {
            let percent = if total > 0 { done as f64 / total as f64 * 100.0 } else { 0.0 };
            let detail = format!("{} / {}", done, total);
            hub::progress(ProgressPayload {
                task_id: task_id.clone(),
                title: "正在获取抽卡记录".into(),
                detail: detail.clone(),
                current: done,
                total,
                percent,
                ..Default::default()
            });
            show_wait(percent, &detail);
        },
        token,
    );
    hide_wait();
    match result {
        Err(e) => {
            hub::notify(NotificationPayload {
                kind: "error".into(),
                title: "获取失败".into(),
                message: e.clone(),
                ..Default::default()
            });
            Err(e)
        }
        Ok(r) => {
            hub::notify(NotificationPayload {
                kind: "success".into(),
                title: "获取完成".into(),
                message: format!("UID {} 共 {} 条记录", uid, r.count),
                ..Default::default()
            });
            Ok(json!({ "count": r.count }))
        }
    }
}

fn main_window(app: &AppHandle) -> Option<tauri::WebviewWindow> {
    app.get_webview_window("main")
}

fn close_main_window(app: &AppHandle) {
    if let Some(win) = main_window(app) {
        if config::get_config_value("Config_MinimizeToTray") != "0" {
            let _ = win.hide();
        } else {
            let _ = win.close();
        }
    }
}

fn is_allowed_path(target: &str) -> bool {
    let game_path = config::get_config_value("Config_GamePath");
    let mut game_dir = String::new();
    if !game_path.is_empty() && game_path != "Null" {
        if let Some(parent) = std::path::Path::new(&game_path).parent() {
            game_dir = parent.to_string_lossy().into_owned();
        }
    }
    let p = std::path::Path::new(target);
    if paths::is_within_data_root(p) {
        return true;
    }
    !game_dir.is_empty() && target == game_dir
}

fn theme_name_of(theme: i64) -> &'static str {
    config::theme_name(theme)
}

/// gacha-local 协议 URL（Windows 上 Tauri 2 自定义协议映射为 http://<scheme>.localhost/）
fn gacha_local_url(rel: &str) -> String {
    if cfg!(windows) {
        format!("http://gacha-local.localhost/{rel}")
    } else {
        format!("gacha-local://localhost/{rel}")
    }
}

/// 主调度入口（在 spawn_blocking 线程执行）
pub fn dispatch(app: &AppHandle, channel: &str, payload: &Value) -> Result<Value, String> {
    let a = Args { payload };
    match channel {
        // ---- app ----
        "app:getInfo" => to_json(&AppInfo {
            version: env!("CARGO_PKG_VERSION").to_string(),
            runtime_version: format!("Tauri v{}", tauri::VERSION),
            engine_version: "WebView2".into(),
            language_version: option_env!("RUSTC_VERSION").unwrap_or("rustc").to_string(),
            name: "GachaTool".into(),
            data_path: paths::data_root().to_string_lossy().into_owned(),
            is_dev: cfg!(debug_assertions),
        }),
        "app:quit" => {
            hub::quit();
            ok_null()
        }
        "app:openExternal" => {
            let url = a.arg("url");
            if !crate::services::util::is_safe_external_url(&url) {
                return Err("不允许打开该协议链接".into());
            }
            hub::open_url(&url);
            ok_null()
        }
        "app:setTheme" => {
            let theme = payload
                .get("theme")
                .and_then(|v| v.as_f64())
                .map(|f| f as i64)
                .unwrap_or(constants::THEME_SYSTEM);
            config::apply_theme(theme);
            ok_null()
        }

        // ---- config ----
        "config:get" => to_json(&config::load_config()),
        "config:set" => to_json(&config::set_config_value(&a.arg("key"), &a.arg("value"))),
        "config:setMany" => to_json(&config::set_config_many(payload.clone())),
        "config:reset" => to_json(&config::reset_config()),

        // ---- window ----
        "window:minimize" => {
            if let Some(w) = main_window(app) {
                let _ = w.minimize();
            }
            ok_null()
        }
        "window:toggleMaximize" => {
            if let Some(w) = main_window(app) {
                if w.is_maximized().unwrap_or(false) {
                    let _ = w.unmaximize();
                } else {
                    let _ = w.maximize();
                }
                Ok(Value::Bool(w.is_maximized().unwrap_or(false)))
            } else {
                Ok(Value::Bool(false))
            }
        }
        "window:close" => {
            close_main_window(app);
            ok_null()
        }
        "window:isMaximized" => Ok(Value::Bool(
            main_window(app).and_then(|w| w.is_maximized().ok()).unwrap_or(false),
        )),
        "window:setAlwaysOnTop" => {
            if let Some(w) = main_window(app) {
                let _ = w.set_always_on_top(a.arg_bool("value"));
            }
            ok_null()
        }
        "window:openGachaWeb" => {
            let url = a.arg("url");
            if !url.contains("aki-game.com") || !url.starts_with("https://") {
                return Err("仅允许打开官方抽卡记录页面".into());
            }
            let parsed: tauri::Url =
                url.parse().map_err(|e| format!("URL 无效: {e}"))?;
            let label = format!("gacha-web-{}", chrono::Utc::now().timestamp_millis());
            WebviewWindowBuilder::new(app, &label, WebviewUrl::External(parsed))
                .title("官方抽卡记录")
                .inner_size(1180.0, 700.0)
                .build()
                .map_err(|e| e.to_string())?;
            ok_null()
        }

        // ---- kuro（库街区每日签到）----
        "kuro:signIn" => to_json(&kurosign::kuro_sign_in()),

        // ---- gacha ----
        "gacha:listUids" => to_json(&gacha::list_uid_summaries()),
        "gacha:parseUrls" => {
            let game_path = config::get_config_value("Config_GamePath");
            if game_path.is_empty() || game_path == "Null" {
                return Ok(json!([]));
            }
            to_json(&gacha::parse_urls_from_log(&game_path))
        }
        "gacha:saveUrl" => {
            let entry: GachaUrlEntry = serde_json::from_value(
                payload.get("entry").cloned().unwrap_or(Value::Null),
            )
            .map_err(|e| e.to_string())?;
            gacha::save_url(&a.arg("uid"), &entry);
            ok_null()
        }
        "gacha:deleteUrl" => {
            gacha::delete_url(&a.arg("uid"));
            ok_null()
        }
        "gacha:copyUrl" => gacha::copy_url(&a.arg("uid")).map(|v| Value::String(v)),
        "gacha:fetch" => fetch_with_progress(&a.arg("uid"), a.arg_bool("force")),
        "gacha:cancelFetch" => {
            gacha::cancel_fetch();
            ok_null()
        }
        "gacha:getStats" => {
            let uid = a.arg("uid");
            let card_pool_id = a.arg_int("cardPoolId");
            let records = database::get_records_for_stats(&uid, card_pool_id);
            to_json(&stats::calculate_statistics(&uid, card_pool_id, records))
        }
        "gacha:importWwgf" => {
            let (uid, imported, skipped) = gacha::import_wwgf(&a.arg("filePath"))?;
            Ok(json!({ "uid": uid, "imported": imported, "skipped": skipped }))
        }
        "gacha:exportWwgf" => {
            gacha::export_wwgf(&a.arg("uid"), &a.arg("filePath"))?;
            ok_null()
        }
        "gacha:clearRecords" => {
            gacha::clear_records(&a.arg("uid"), a.arg_bool("clearLink"));
            ok_null()
        }
        "gacha:backupDb" => database::backup_database().map(|v| Value::String(v)),
        "gacha:listBackups" => to_json(&database::list_db_backups()),
        "gacha:restoreDb" => {
            database::restore_database(&a.arg("filePath"))?;
            ok_null()
        }
        "gacha:checkDb" => to_json(&database::check_database()),

        // ---- records ----
        "records:query" => {
            let query: RecordQuery = a.decode()?;
            to_json(&database::query_records(&query))
        }
        "records:create" => {
            let row: GachaRecordRow = a.decode()?;
            to_json(&database::create_record(&row))
        }
        "records:update" => {
            let row: GachaRecordRow = a.decode()?;
            to_json(&database::update_record(&row))
        }
        "records:delete" => {
            database::delete_record(&a.arg("id"));
            ok_null()
        }
        "records:exportCsv" => {
            #[derive(serde::Deserialize, Default)]
            #[serde(default)]
            struct Req {
                #[serde(default)]
                file_path: String,
                #[serde(default)]
                query: RecordQuery,
            }
            let req: Req = a.decode()?;
            stats::export_csv(&req.file_path, &req.query)?;
            ok_null()
        }

        // ---- home ----
        "home:getPosts" => {
            let category = home::home_post_category(&a.arg("category"));
            let refresh = a.arg_bool("refresh");
            to_json(&home::get_posts(category, refresh))
        }
        "home:getBanners" => to_json(&home::get_banners(a.arg_bool("refresh"))),
        "home:getBackground" => {
            let (_, ok) = home::ensure_background(a.arg_bool("refresh"));
            if ok {
                Ok(Value::String(gacha_local_url("Background/home_1.jpg")))
            } else {
                Ok(Value::Null)
            }
        }
        "home:getVideo" => {
            let (src, cached) = home::ensure_video();
            Ok(json!({ "src": src, "cached": cached }))
        }
        "home:selectGamePath" => {
            use tauri_plugin_dialog::DialogExt;
            let selected = app
                .dialog()
                .file()
                .add_filter("游戏程序", &["*.exe"])
                .set_title("选择鸣潮游戏可执行文件")
                .blocking_pick_file();
            let Some(selected) = selected else { return ok_null() };
            let selected = selected.to_string();
            let base = std::path::Path::new(&selected)
                .file_name()
                .map(|f| f.to_string_lossy().into_owned())
                .unwrap_or_default();
            if !base.eq_ignore_ascii_case(constants::GAME_EXE_NAME) {
                return Err(format!("请选择 {}", constants::GAME_EXE_NAME));
            }
            Ok(Value::String(selected))
        }
        "home:checkGamePath" => {
            let path = a.arg("path");
            to_json(&crate::services::util::check_game_path(&path))
        }

        // ---- logs ----
        "logs:list" => to_json(&logger::list_logs()),
        "logs:read" => logger::read_log(&a.arg("fileName")).map(|v| Value::String(v)),
        "logs:clear" => {
            logger::clear_logs();
            ok_null()
        }
        "logs:openDirectory" => {
            hub::open_path(&paths::data_root().to_string_lossy());
            ok_null()
        }

        // ---- sql ----
        "sql:initDemo" => {
            database::init_demo_database(false);
            ok_null()
        }
        "sql:resetDemo" => {
            database::init_demo_database(true);
            ok_null()
        }
        "sql:execute" => {
            #[derive(serde::Deserialize, Default)]
            #[serde(default)]
            struct Req {
                #[serde(default)]
                sql: String,
                #[serde(default)]
                params: Vec<Value>,
            }
            let req: Req = a.decode()?;
            database::init_demo_database(false);
            to_json(&database::execute_demo_sql(&req.sql, &req.params))
        }

        // ---- fs ----
        "fs:openFile" => {
            use tauri_plugin_dialog::DialogExt;
            let mut dlg = app.dialog().file().set_title(&a.arg("title"));
            if let Some(filters) = payload.get("filters").and_then(|f| f.as_array()) {
                for f in filters {
                    let name = f.get("name").and_then(|n| n.as_str()).unwrap_or("").to_string();
                    let mut parts: Vec<String> = Vec::new();
                    if let Some(exts) = f.get("extensions").and_then(|e| e.as_array()) {
                        for e in exts {
                            if let Some(s) = e.as_str() {
                                parts.push(format!("*.{s}"));
                            }
                        }
                    }
                    if parts.is_empty() {
                        parts.push("*.*".into());
                    }
                    let refs: Vec<&str> = parts.iter().map(|s| s.as_str()).collect();
                    dlg = dlg.add_filter(&name, &refs);
                }
            }
            match dlg.blocking_pick_file() {
                Some(p) => Ok(Value::String(p.to_string())),
                None => Ok(Value::Null),
            }
        }
        "fs:saveFile" => {
            use tauri_plugin_dialog::DialogExt;
            let mut dlg = app
                .dialog()
                .file()
                .set_title(&a.arg("title"))
                .set_file_name(&a.arg("defaultName"));
            if let Some(filters) = payload.get("filters").and_then(|f| f.as_array()) {
                for f in filters {
                    let name = f.get("name").and_then(|n| n.as_str()).unwrap_or("").to_string();
                    if let Some(exts) = f.get("extensions").and_then(|e| e.as_array()) {
                        if let Some(e0) = exts.first().and_then(|e| e.as_str()) {
                            if !e0.is_empty() && e0 != "*" {
                                dlg = dlg.add_filter(&name, &[&format!("*.{e0}")]);
                            }
                        }
                    }
                }
            }
            match dlg.blocking_save_file() {
                Some(p) => Ok(Value::String(p.to_string())),
                None => Ok(Value::Null),
            }
        }
        "fs:openPath" => {
            let target = a.arg("target");
            if !is_allowed_path(&target) {
                return Err("路径不在授权范围内".into());
            }
            hub::open_path(&target);
            ok_null()
        }
        "fs:openDataDir" => {
            paths::ensure_directories();
            let root = paths::app_root();
            hub::open_path(&root.to_string_lossy());
            Ok(Value::String(root.to_string_lossy().into_owned()))
        }

        // ---- system ----
        "system:clipboardWrite" => {
            app.clipboard().write_text(a.arg("text")).map_err(|e| e.to_string())?;
            ok_null()
        }
        "system:clipboardRead" => {
            let text = app.clipboard().read_text().map_err(|e| e.to_string())?;
            Ok(Value::String(text))
        }
        "system:showNotification" => {
            let title = a.arg("title");
            let body = a.arg("body");
            Ok(Value::Bool(hub::system_notify(&title, &body)))
        }
        "system:setStartOnLogin" => {
            crate::platform::set_start_on_login(a.arg_bool("enabled"));
            ok_null()
        }
        "system:getTheme" => {
            let theme = config::get_config_value("Config_DayNight")
                .parse()
                .unwrap_or(constants::THEME_DARK);
            Ok(Value::String(theme_name_of(theme).to_string()))
        }
        "system:writeLog" => {
            let level = match a.arg("level").as_str() {
                "warn" => logger::LOG_WARN,
                "error" => logger::LOG_ERROR,
                _ => logger::LOG_INFO,
            };
            let mut scope = a.arg("scope");
            if scope.is_empty() {
                scope = "renderer".into();
            }
            logger::log(level, &a.arg("message"), &scope);
            ok_null()
        }

        // ---- updater ----
        "updater:check" => {
            let info = updater::check_update();
            match info {
                Some(i) => to_json(&i),
                None => Ok(Value::Null),
            }
        }
        "updater:download" => {
            let url = a.arg("url");
            let _ = std::fs::create_dir_all(paths::updates_dir());
            let target = updater::download_update(&url, &|current, total| {
                let percent = if total > 0 { current as f64 / total as f64 * 100.0 } else { 0.0 };
                hub::progress(ProgressPayload {
                    task_id: "update".into(),
                    title: "正在下载更新".into(),
                    detail: format!("{} / {}", current, total),
                    current,
                    total,
                    percent,
                    ..Default::default()
                });
            })?;
            Ok(Value::String(target))
        }
        "updater:install" => {
            updater::install_update(&a.arg("filePath"))?;
            ok_null()
        }

        // ---- debug ----
        "debug:fontStatus" => Ok(Value::Bool(updater::is_fluent_icon_font_installed())),
        "debug:openFontSettings" => {
            updater::open_font_settings();
            ok_null()
        }
        "debug:backupData" => backup::backup_data().map(|v| Value::String(v)),
        "debug:restoreData" => {
            backup::restore_data(&a.arg("filePath"))?;
            ok_null()
        }
        "debug:clearData" => {
            backup::clear_data();
            ok_null()
        }
        "debug:paths" => Ok(json!({
            "config": paths::config_path().to_string_lossy(),
            "database": paths::database_path().to_string_lossy(),
            "root": paths::app_root().to_string_lossy(),
        })),

        // ---- yh（异环） ----
        "yh:pendingAuth" => Ok(tajiduo::service::pending_auth_json()),
        "yh:sendCode" => {
            let info = tajiduo::service::yh_start_auth(&a.arg("phone"), a.arg_bool("force"))?;
            to_json(&info)
        }
        "yh:login" => {
            let info = tajiduo::service::yh_complete_auth(&a.arg("sessionId"), &a.arg("code"))?;
            to_json(&info)
        }
        "yh:listAccounts" => to_json(&tajiduo::service::yh_list_accounts()),
        "yh:removeAccount" => {
            tajiduo::service::yh_remove_account(&a.arg("id"));
            ok_null()
        }
        "yh:refresh" => {
            let result = tajiduo::service::yh_refresh_account(&a.arg("accountId"))?;
            hub::notify(NotificationPayload {
                kind: "success".into(),
                title: "异环数据已更新".into(),
                message: format!("{} · 共 {} 条出货明细", result.role_name, result.total_detail),
                ..Default::default()
            });
            to_json(&result)
        }
        "yh:loadLocal" => {
            let data = tajiduo::service::yh_load_local_gacha(&a.arg("accountId"));
            match data {
                Some(g) => to_json(&g),
                None => Ok(Value::Null),
            }
        }
        "yh:importSeed" => {
            let added = tajiduo::service::import_seed(&a.arg("filePath"), &a.arg("accountId"))?;
            hub::notify(NotificationPayload {
                kind: "success".into(),
                title: "历史导入完成".into(),
                message: format!("新增 {} 条出货明细", added),
                ..Default::default()
            });
            Ok(json!({ "added": added }))
        }
        "yh:queryRecords" => {
            let query: yhdb::YhRecordQuery = a.decode()?;
            to_json(&yhdb::yh_query_records(&query))
        }
        "yh:updateRecord" => {
            let patch = payload.get("patch").cloned().unwrap_or(json!({}));
            yhdb::yh_update_record(&a.arg("drawKey"), &patch);
            ok_null()
        }
        "yh:deleteRecord" => {
            yhdb::yh_delete_record(&a.arg("drawKey"));
            ok_null()
        }
        "yh:exportCsv" => {
            #[derive(serde::Deserialize, Default)]
            #[serde(default)]
            struct Req {
                #[serde(default)]
                query: yhdb::YhRecordQuery,
                #[serde(default)]
                file_path: String,
            }
            let req: Req = a.decode()?;
            let count = tajiduo::service::yh_export_csv(&req.query, &req.file_path)?;
            Ok(Value::Number(count.into()))
        }

        _ => Err(format!("未知通道: {channel}")),
    }
}
