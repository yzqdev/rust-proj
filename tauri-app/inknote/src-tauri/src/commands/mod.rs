//! Commands 层：参数校验 + 调用 repo/service，不直接写 SQL。

pub mod app;
pub mod backup;
pub mod data;
pub mod docs;
pub mod folders;
pub mod resources;
pub mod search;
pub mod settings;
pub mod spaces;
pub mod tags;
pub mod tasks;

use serde_json::Value;

use crate::error::{AppError, AppResult};
use crate::state::AppState;

/// 校验字符串参数：非字符串 / 空 / 超长均报错。
pub fn s(value: &Value, field: &str, max: usize) -> AppResult<String> {
    let Some(raw) = value.as_str() else {
        return Err(AppError::Invalid(format!("{field} 必须是字符串")));
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::Invalid(format!("{field} 不能为空")));
    }
    if trimmed.chars().count() > max {
        return Err(AppError::Invalid(format!("{field} 过长(最多 {max} 字)")));
    }
    Ok(trimmed.to_string())
}

/// 校验整数参数。
pub fn n(value: &Value) -> AppResult<i64> {
    value
        .as_i64()
        .ok_or_else(|| AppError::Invalid("无效的数字参数".into()))
}

/// 可选整数：null 或缺省 → None。
pub fn on(value: &Value) -> AppResult<Option<i64>> {
    match value {
        Value::Null => Ok(None),
        _ => Ok(Some(n(value)?)),
    }
}

/// 加锁访问数据库；锁中毒时恢复内部值继续使用。
pub fn with_db<T>(state: &tauri::State<'_, AppState>, f: impl FnOnce(&rusqlite::Connection) -> AppResult<T>) -> AppResult<T> {
    let guard = state.db.lock().unwrap_or_else(|e| e.into_inner());
    f(&guard)
}

/// 加锁访问设置缓存。
pub fn with_settings<T>(state: &tauri::State<'_, AppState>, f: impl FnOnce(&crate::models::AppSettings) -> T) -> T {
    let guard = state.settings.lock().unwrap_or_else(|e| e.into_inner());
    f(&guard)
}
