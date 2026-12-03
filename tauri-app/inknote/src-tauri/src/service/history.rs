//! 搜索历史：JSON 文件存储，最多 20 条。

use std::path::Path;

use crate::error::AppResult;

pub fn read_history(path: &Path) -> Vec<String> {
    let Ok(raw) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str::<Vec<String>>(&raw)
        .unwrap_or_default()
        .into_iter()
        .filter(|s| !s.is_empty())
        .take(20)
        .collect()
}

pub fn add_history(path: &Path, query: &str) -> AppResult<bool> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(false);
    }
    let mut list = read_history(path);
    list.retain(|x| x != q);
    list.insert(0, q.to_string());
    list.truncate(20);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, serde_json::to_string(&list)?)?;
    Ok(true)
}

pub fn clear_history(path: &Path) -> AppResult<bool> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(true),
        Err(e) => Err(e.into()),
    }
}
