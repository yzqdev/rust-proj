//! 与前端共享类型对应的 DTO。字段命名与前端 TS 契约一致（camelCase）。

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Space {
    pub id: i64,
    pub name: String,
    pub icon: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    pub id: i64,
    pub space_id: i64,
    pub parent_id: Option<i64>,
    pub name: String,
    pub sort_order: i64,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TagInfo {
    pub id: i64,
    pub name: String,
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocSummary {
    pub id: i64,
    pub space_id: i64,
    pub folder_id: Option<i64>,
    pub title: String,
    pub favorite: bool,
    pub pinned: bool,
    pub created_at: i64,
    pub updated_at: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<TagInfo>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Doc {
    pub id: i64,
    pub space_id: i64,
    pub folder_id: Option<i64>,
    pub title: String,
    pub content: String,
    pub favorite: bool,
    pub pinned: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkDoc {
    pub id: i64,
    pub title: String,
    pub space_id: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocDetail {
    pub id: i64,
    pub space_id: i64,
    pub folder_id: Option<i64>,
    pub title: String,
    pub content: String,
    pub favorite: bool,
    pub pinned: bool,
    pub created_at: i64,
    pub updated_at: i64,
    pub tags: Vec<TagInfo>,
    pub outgoing_links: Vec<LinkDoc>,
    pub backlinks: Vec<LinkDoc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocVersion {
    pub id: i64,
    pub doc_id: i64,
    pub title: String,
    pub content: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: i64,
    pub title: String,
    pub notes: String,
    pub status: String,
    pub priority: i64,
    pub due_date: Option<i64>,
    pub parent_id: Option<i64>,
    pub doc_id: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
    pub completed_at: Option<i64>,
    pub tags: Vec<TagInfo>,
    pub children: Vec<Task>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Resource {
    pub id: i64,
    pub name: String,
    pub rel_path: String,
    pub mime: String,
    pub size: i64,
    pub kind: String,
    pub created_at: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub doc_count: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    pub id: i64,
    pub title: String,
    pub excerpt: String,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResults {
    pub docs: Vec<SearchHit>,
    pub tasks: Vec<Task>,
    pub tags: Vec<TagInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardStats {
    pub docs: i64,
    pub tasks: i64,
    pub done_tasks: i64,
    pub resources: i64,
    pub spaces: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardData {
    pub stats: DashboardStats,
    pub recent_docs: Vec<DocSummary>,
    pub favorite_docs: Vec<DocSummary>,
    pub today_tasks: Vec<Task>,
    pub upcoming_tasks: Vec<Task>,
    pub recent_done: Vec<Task>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarRangeData {
    pub tasks: Vec<Task>,
    pub notes: Vec<DocSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupInfo {
    pub name: String,
    pub created_at: i64,
    pub size: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupResult {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageStats {
    pub db_size: i64,
    pub attachments_size: i64,
    pub backups_size: i64,
    pub integrity: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowBounds {
    pub x: Option<i64>,
    pub y: Option<i64>,
    pub width: i64,
    pub height: i64,
    pub is_maximized: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub theme: String,
    pub editor_font_size: i64,
    pub autosave_interval_ms: i64,
    pub auto_backup: bool,
    pub backup_keep: i64,
    pub minimize_to_tray: bool,
    pub remember_window: bool,
    pub window_bounds: Option<WindowBounds>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionsInfo {
    pub app: String,
    pub tauri: String,
    pub webview: String,
    pub rust: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportDoc {
    pub id: i64,
    pub space_id: i64,
    pub folder_id: Option<i64>,
    pub title: String,
    pub content: String,
    pub favorite: bool,
    pub pinned: bool,
    pub created_at: i64,
    pub updated_at: i64,
    pub tag_names: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportTask {
    pub id: i64,
    pub title: String,
    pub notes: String,
    pub status: String,
    pub priority: i64,
    pub due_date: Option<i64>,
    pub parent_id: Option<i64>,
    pub doc_id: Option<i64>,
    pub sort_order: i64,
    pub created_at: i64,
    pub updated_at: i64,
    pub completed_at: Option<i64>,
    pub tag_names: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportPayload {
    pub app: String,
    pub version: i64,
    pub exported_at: String,
    pub spaces: Vec<Space>,
    pub folders: Vec<Folder>,
    pub docs: Vec<ExportDoc>,
    pub tasks: Vec<ExportTask>,
    pub tags: Vec<TagInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub docs: i64,
    pub tasks: i64,
    pub spaces: i64,
    pub folders: i64,
    pub tags: i64,
    pub skipped: i64,
}
