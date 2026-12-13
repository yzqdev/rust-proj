use std::path::PathBuf;

use crate::errors::{AppError, AppResult};

pub fn app_data_dir() -> AppResult<PathBuf> {
    let base = dirs::data_dir().ok_or_else(|| {
        AppError::InvalidArgument("cannot resolve application data directory".into())
    })?;
    let dir = base.join("starward-tauri");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

pub fn ensure_within(path: &PathBuf, root: &PathBuf) -> AppResult<()> {
    let canonical_path = path.canonicalize().unwrap_or_else(|_| path.clone());
    let canonical_root = root.canonicalize().unwrap_or_else(|_| root.clone());
    if !canonical_path.starts_with(&canonical_root) {
        return Err(AppError::InvalidArgument(
            "path is outside the allowed root".into(),
        ));
    }
    Ok(())
}
