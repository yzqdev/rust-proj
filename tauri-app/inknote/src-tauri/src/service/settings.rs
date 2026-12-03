//! 应用设置：读写 settings.json（原子写），带内存缓存。

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::AppResult;
use crate::models::{AppSettings, WindowBounds};

pub fn default_settings() -> AppSettings {
    AppSettings {
        theme: "system".to_string(),
        editor_font_size: 14,
        autosave_interval_ms: 1500,
        auto_backup: false,
        backup_keep: 10,
        minimize_to_tray: false,
        remember_window: true,
        window_bounds: None,
    }
}

const THEMES: &[&str] = &["light", "dark", "system"];

fn clamp_number(value: &serde_json::Value, min: i64, max: i64, fallback: i64) -> i64 {
    match value.as_i64() {
        Some(n) => n.clamp(min, max),
        None => match value.as_f64() {
            Some(f) if f.is_finite() => (f.round() as i64).clamp(min, max),
            _ => fallback,
        },
    }
}

#[derive(Serialize, Deserialize, Default)]
struct RawSettings {
    theme: Option<String>,
    editor_font_size: Option<serde_json::Value>,
    autosave_interval_ms: Option<serde_json::Value>,
    auto_backup: Option<bool>,
    backup_keep: Option<serde_json::Value>,
    minimize_to_tray: Option<bool>,
    remember_window: Option<bool>,
    window_bounds: Option<RawBounds>,
}

#[derive(Serialize, Deserialize)]
struct RawBounds {
    x: Option<serde_json::Value>,
    y: Option<serde_json::Value>,
    width: Option<serde_json::Value>,
    height: Option<serde_json::Value>,
    is_maximized: Option<bool>,
}

pub fn read_settings(path: &Path) -> AppSettings {
    let defaults = default_settings();
    let Ok(raw) = std::fs::read_to_string(path) else {
        return defaults;
    };
    let Ok(parsed) = serde_json::from_str::<RawSettings>(&raw) else {
        return defaults;
    };
    AppSettings {
        theme: parsed
            .theme
            .filter(|t| THEMES.contains(&t.as_str()))
            .unwrap_or_else(|| defaults.theme.clone()),
        editor_font_size: clamp_number(
            parsed.editor_font_size.as_ref().unwrap_or(&serde_json::Value::Null),
            12,
            22,
            defaults.editor_font_size,
        ),
        autosave_interval_ms: clamp_number(
            parsed.autosave_interval_ms.as_ref().unwrap_or(&serde_json::Value::Null),
            500,
            10000,
            defaults.autosave_interval_ms,
        ),
        auto_backup: parsed.auto_backup == Some(true),
        backup_keep: clamp_number(
            parsed.backup_keep.as_ref().unwrap_or(&serde_json::Value::Null),
            3,
            50,
            defaults.backup_keep,
        ),
        minimize_to_tray: parsed.minimize_to_tray == Some(true),
        remember_window: parsed.remember_window.unwrap_or(defaults.remember_window),
        window_bounds: parsed.window_bounds.and_then(|b| {
            let width = b.width.as_ref().and_then(|v| v.as_i64())?;
            let height = b.height.as_ref().and_then(|v| v.as_i64())?;
            Some(WindowBounds {
                x: b.x.as_ref().and_then(|v| v.as_i64()),
                y: b.y.as_ref().and_then(|v| v.as_i64()),
                width,
                height,
                is_maximized: b.is_maximized == Some(true),
            })
        }),
    }
}

/// 原子写：临时文件 + 重命名，避免中断导致文件损坏。
pub fn write_settings(path: &Path, settings: &AppSettings) -> AppResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(settings)?)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

/// 合并 patch（校验与钳制与原实现一致）。
pub fn apply_patch(current: &AppSettings, patch: serde_json::Value) -> AppSettings {
    let mut next = current.clone();
    if let Some(theme) = patch.get("theme").and_then(|v| v.as_str()) {
        if THEMES.contains(&theme) {
            next.theme = theme.to_string();
        }
    }
    if let Some(v) = patch.get("editorFontSize") {
        next.editor_font_size = clamp_number(v, 12, 22, next.editor_font_size);
    }
    if let Some(v) = patch.get("autosaveIntervalMs") {
        next.autosave_interval_ms = clamp_number(v, 500, 10000, next.autosave_interval_ms);
    }
    if let Some(v) = patch.get("autoBackup").and_then(|v| v.as_bool()) {
        next.auto_backup = v;
    }
    if let Some(v) = patch.get("backupKeep") {
        next.backup_keep = clamp_number(v, 3, 50, next.backup_keep);
    }
    if let Some(v) = patch.get("minimizeToTray").and_then(|v| v.as_bool()) {
        next.minimize_to_tray = v;
    }
    if let Some(v) = patch.get("rememberWindow").and_then(|v| v.as_bool()) {
        next.remember_window = v;
    }
    next
}

/// 窗口关闭前保存尺寸与最大化状态（rememberWindow 关闭时清空记录）。
pub fn save_window_bounds(path: &Path, current: &AppSettings, bounds: &WindowBounds) -> AppResult<AppSettings> {
    let mut next = current.clone();
    next.window_bounds = if next.remember_window { Some(bounds.clone()) } else { None };
    write_settings(path, &next)?;
    Ok(next)
}
