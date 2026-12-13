use crate::{
    application::state::AppState,
    database::Database,
    errors::{AppError, AppResult},
    models::{AppSettings, DataPaths, Game, PlaySession, ScreenshotEntry},
    repositories::games::GameRepository,
    services::{filesystem, playtime},
};
use tauri::State;

#[tauri::command]
pub fn list_games(state: State<'_, AppState>) -> AppResult<Vec<Game>> {
    let db = state.db.lock().map_err(|e| AppError::Unsupported(e.to_string()))?;
    GameRepository::new(&db).list()
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> AppResult<AppSettings> {
    let db = state.db.lock().map_err(|e| AppError::Unsupported(e.to_string()))?;
    let mut stmt = db.conn().prepare("SELECT key, value FROM settings")?;
    let map = stmt
        .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))?
        .collect::<Result<std::collections::HashMap<_, _>, _>>()?;
    Ok(AppSettings {
        language: map.get("language").cloned().unwrap_or_else(|| "zh-CN".into()),
        theme: map.get("theme").cloned().unwrap_or_else(|| "dark".into()),
        background_blur: map
            .get("backgroundBlur")
            .and_then(|v| v.parse().ok())
            .unwrap_or(true),
        close_action: map.get("closeAction").cloned().unwrap_or_else(|| "ask".into()),
        window_width: map.get("windowWidth").and_then(|v| v.parse().ok()).unwrap_or(1200),
        window_height: map.get("windowHeight").and_then(|v| v.parse().ok()).unwrap_or(720),
    })
}

#[tauri::command]
pub fn set_setting(state: State<'_, AppState>, key: String, value: String) -> AppResult<()> {
    let db = state.db.lock().map_err(|e| AppError::Unsupported(e.to_string()))?;
    db.conn().execute(
        "INSERT INTO settings(key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
        rusqlite::params![key, value],
    )?;
    Ok(())
}

#[tauri::command]
pub fn list_play_sessions(state: State<'_, AppState>) -> AppResult<Vec<PlaySession>> {
    let db = state.db.lock().map_err(|e| AppError::Unsupported(e.to_string()))?;
    let mut stmt = db.conn().prepare(
        "SELECT id, game_id, started_at, ended_at, duration_seconds FROM play_sessions ORDER BY started_at DESC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(PlaySession {
            id: row.get(0)?,
            game_id: row.get(1)?,
            started_at: row.get(2)?,
            ended_at: row.get(3)?,
            duration_seconds: row.get(4)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

#[tauri::command]
pub fn check_game_running(process_name: String) -> AppResult<bool> {
    crate::platform::windows::is_process_running(&process_name)
}

#[tauri::command]
pub fn placeholder_info(feature: String) -> AppResult<String> {
    Ok(format!(
        "Feature '{}' is preserved as a structured placeholder. Migration pending.",
        feature
    ))
}

/// Returns application data paths. Never points to the original Starward data folder.
#[tauri::command]
pub fn get_data_paths() -> AppResult<DataPaths> {
    let data_dir = filesystem::app_data_dir()?;
    let screenshot_dir = data_dir.join("screenshots");
    std::fs::create_dir_all(&screenshot_dir)?;
    Ok(DataPaths {
        data_dir: data_dir.to_string_lossy().into_owned(),
        database: Database::path()?.to_string_lossy().into_owned(),
        screenshot_dir: screenshot_dir.to_string_lossy().into_owned(),
    })
}

/// Scans a directory for image files. Read-only, no database writes.
#[tauri::command]
pub fn scan_screenshots(directory: String) -> AppResult<Vec<ScreenshotEntry>> {
    let root = std::path::PathBuf::from(&directory);
    if !root.is_dir() {
        return Err(AppError::InvalidArgument("directory does not exist".into()));
    }
    let mut entries = Vec::new();
    for item in std::fs::read_dir(&root)? {
        let item = item?;
        let path = item.path();
        if !path.is_file() {
            continue;
        }
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp" | "bmp") {
            continue;
        }
        let metadata = item.metadata()?;
        let created = metadata.created().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| chrono::DateTime::from_timestamp(d.as_secs() as i64, 0).map(|dt| dt.to_rfc3339()))
            .flatten();
        entries.push(ScreenshotEntry {
            path: path.to_string_lossy().into_owned(),
            file_name: item.file_name().to_string_lossy().into_owned(),
            created_at: created,
            size: metadata.len(),
        });
    }
    entries.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    Ok(entries)
}

/// Backs up the independent Starward Tauri database into its data directory.
#[tauri::command]
pub fn backup_database() -> AppResult<String> {
    let data_dir = filesystem::app_data_dir()?;
    let backup_dir = data_dir.join("backup");
    std::fs::create_dir_all(&backup_dir)?;
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S").to_string();
    let target = backup_dir.join(format!("starward-{}.db", stamp));
    std::fs::copy(Database::path()?, &target)?;
    Ok(target.to_string_lossy().into_owned())
}

/// Records a completed play session in the independent database.
#[tauri::command]
pub fn record_play_session(state: State<'_, AppState>, game_id: String, duration_seconds: i64) -> AppResult<PlaySession> {
    playtime::validate_game_id(&game_id)?;
    let session = playtime::build_session(&game_id, duration_seconds);
    let db = state.db.lock().map_err(|e| AppError::Unsupported(e.to_string()))?;
    db.conn().execute(
        "INSERT INTO play_sessions(id, game_id, started_at, ended_at, duration_seconds) VALUES (?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![session.id, session.game_id, session.started_at, session.ended_at, session.duration_seconds],
    )?;
    Ok(session)
}
