use crate::{errors::AppResult, models::PlaySession};
use uuid::Uuid;

pub fn build_session(game_id: &str, seconds: i64) -> PlaySession {
    let now = chrono::Local::now().to_rfc3339();
    PlaySession {
        id: Uuid::new_v4().to_string(),
        game_id: game_id.to_string(),
        started_at: now.clone(),
        ended_at: Some(now),
        duration_seconds: seconds,
    }
}

pub fn format_duration(seconds: i64) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    format!("{}h {}m", hours, minutes)
}

pub fn validate_game_id(game_id: &str) -> AppResult<()> {
    if game_id.is_empty() || game_id.len() > 64 {
        return Err(crate::errors::AppError::InvalidArgument(
            "invalid game id".into(),
        ));
    }
    Ok(())
}
