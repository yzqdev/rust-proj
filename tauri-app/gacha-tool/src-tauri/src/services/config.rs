//! services/config.rs —— 对应 Go services/config.go。
//! 配置文件 config.toml；带内存缓存；coerce 逻辑与 Go 版一致（非空字符串优先）。

use crate::services::constants::default_config;
use crate::services::hub;
use crate::services::paths::{config_path, ensure_directories};
use crate::services::types::AppConfig;
use std::sync::Mutex;

static CONFIG_CACHE: Mutex<Option<AppConfig>> = Mutex::new(None);

fn write_config_file(cfg: &AppConfig) -> Result<(), String> {
    ensure_directories();
    let content = toml::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    std::fs::write(config_path(), content).map_err(|e| e.to_string())
}

/// 已知键之外补默认值（与原 coerce 行为一致：非空字符串优先）
fn coerce_config(parsed: AppConfig) -> AppConfig {
    let mut cfg = default_config();
    let set_if = |dst: &mut String, v: &str| {
        if !v.is_empty() {
            *dst = v.to_string();
        }
    };
    set_if(&mut cfg.config_auto_check_update, &parsed.config_auto_check_update);
    set_if(&mut cfg.config_day_night, &parsed.config_day_night);
    set_if(&mut cfg.config_game_path, &parsed.config_game_path);
    set_if(&mut cfg.config_update_service, &parsed.config_update_service);
    set_if(&mut cfg.config_first_run, &parsed.config_first_run);
    set_if(&mut cfg.config_first_run_status, &parsed.config_first_run_status);
    set_if(&mut cfg.config_console_mode, &parsed.config_console_mode);
    set_if(&mut cfg.config_terminal_mode, &parsed.config_terminal_mode);
    set_if(&mut cfg.config_admin_mode, &parsed.config_admin_mode);
    set_if(&mut cfg.config_minimize_to_tray, &parsed.config_minimize_to_tray);
    set_if(&mut cfg.config_start_on_login, &parsed.config_start_on_login);
    set_if(&mut cfg.config_animations, &parsed.config_animations);
    set_if(&mut cfg.config_background_enabled, &parsed.config_background_enabled);
    set_if(&mut cfg.config_keyword, &parsed.config_keyword);
    set_if(&mut cfg.config_kuro_token, &parsed.config_kuro_token);
    cfg
}

/// 载入配置；缺失文件写默认值，解析失败回退默认
pub fn load_config() -> AppConfig {
    let mut cache = CONFIG_CACHE.lock().unwrap();
    if let Some(c) = cache.as_ref() {
        return c.clone();
    }
    let file = config_path();
    let cfg = if !file.exists() {
        ensure_directories();
        let cfg = default_config();
        let _ = write_config_file(&cfg);
        cfg
    } else {
        match std::fs::read(&file) {
            Err(_) => default_config(),
            Ok(raw) => match toml::from_str::<AppConfig>(&String::from_utf8_lossy(&raw)) {
                Ok(parsed) => coerce_config(parsed),
                Err(_) => {
                    let cfg = default_config();
                    let _ = write_config_file(&cfg);
                    cfg
                }
            },
        }
    };
    *cache = Some(cfg.clone());
    cfg
}

pub fn save_config(cfg: AppConfig) {
    let _ = write_config_file(&cfg);
    *CONFIG_CACHE.lock().unwrap() = Some(cfg);
}

pub fn get_config_value(key: &str) -> String {
    let cfg = load_config();
    match key {
        "Config_AutoCheckUpdate" => cfg.config_auto_check_update,
        "Config_DayNight" => cfg.config_day_night,
        "Config_GamePath" => cfg.config_game_path,
        "Config_UpdateService" => cfg.config_update_service,
        "Config_FirstRun" => cfg.config_first_run,
        "Config_FirstRunStatus" => cfg.config_first_run_status,
        "Config_ConsoleMode" => cfg.config_console_mode,
        "Config_TerminalMode" => cfg.config_terminal_mode,
        "Config_AdminMode" => cfg.config_admin_mode,
        "Config_MinimizeToTray" => cfg.config_minimize_to_tray,
        "Config_StartOnLogin" => cfg.config_start_on_login,
        "Config_Animations" => cfg.config_animations,
        "Config_BackgroundEnabled" => cfg.config_background_enabled,
        "Config_Keyword" => cfg.config_keyword,
        "Config_KuroToken" => cfg.config_kuro_token,
        _ => String::new(),
    }
}

pub fn set_config_value(key: &str, value: &str) -> AppConfig {
    let mut cfg = load_config();
    match key {
        "Config_AutoCheckUpdate" => cfg.config_auto_check_update = value.into(),
        "Config_DayNight" => cfg.config_day_night = value.into(),
        "Config_GamePath" => cfg.config_game_path = value.into(),
        "Config_UpdateService" => cfg.config_update_service = value.into(),
        "Config_FirstRun" => cfg.config_first_run = value.into(),
        "Config_FirstRunStatus" => cfg.config_first_run_status = value.into(),
        "Config_ConsoleMode" => cfg.config_console_mode = value.into(),
        "Config_TerminalMode" => cfg.config_terminal_mode = value.into(),
        "Config_AdminMode" => cfg.config_admin_mode = value.into(),
        "Config_MinimizeToTray" => cfg.config_minimize_to_tray = value.into(),
        "Config_StartOnLogin" => cfg.config_start_on_login = value.into(),
        "Config_Animations" => cfg.config_animations = value.into(),
        "Config_BackgroundEnabled" => cfg.config_background_enabled = value.into(),
        "Config_Keyword" => cfg.config_keyword = value.into(),
        "Config_KuroToken" => cfg.config_kuro_token = value.into(),
        _ => {}
    }
    save_config(cfg.clone());
    cfg
}

/// 应用主题（0 系统 1 浅 2 深）
pub fn apply_theme(theme: i64) {
    hub::theme_changed(&theme_name(theme));
}

pub fn theme_name(theme: i64) -> &'static str {
    match theme {
        crate::services::constants::THEME_LIGHT => "light",
        crate::services::constants::THEME_DARK => "dark",
        _ => "system",
    }
}

/// 首次运行判定：Config_FirstRun != '0'（与 Go 版 API 对齐保留）
#[allow(dead_code)]
pub fn is_first_run() -> bool {
    get_config_value("Config_FirstRun") != "0"
}

/// 完成首启向导（与 Go 版 API 对齐保留）
#[allow(dead_code)]
pub fn complete_first_run() {
    set_config_many(serde_json::json!({
        "Config_FirstRun": "0",
        "Config_FirstRunStatus": "0"
    }));
}

/// 批量设置配置（Go: partial 仅接受字符串值）
pub fn set_config_many(partial: serde_json::Value) -> AppConfig {
    if let Some(map) = partial.as_object() {
        for (k, v) in map {
            if let Some(s) = v.as_str() {
                set_config_value(k, s);
            }
        }
    }
    load_config()
}

/// 重置为默认配置
pub fn reset_config() -> AppConfig {
    let cfg = default_config();
    save_config(cfg.clone());
    cfg
}
