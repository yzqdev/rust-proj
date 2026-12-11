use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NotePage {
    pub id: String,
    pub title: String,
    pub content: String,
    pub read_only: bool,
    pub pinned: bool,
    pub order: i32,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecycleItem {
    pub id: String,
    pub title: String,
    pub content: String,
    pub deleted_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct NotesData {
    pub pages: Vec<NotePage>,
    pub recycle_bin: Vec<RecycleItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub hotkey_mods: i32,
    pub hotkey_key: i32,
    pub start_with_windows: bool,
    pub show_line_numbers: bool,
    pub word_wrap: bool,
    pub opacity: f64,
    pub font_name: String,
    pub font_size: f32,
    pub tab_shortcuts: std::collections::HashMap<String, String>,
    pub reminder_minutes: i32,
    pub clipboard_collect: bool,
    pub quick_copy: bool,
    pub trigger_corner: bool,
    pub trigger_corner_position: String,
    pub trigger_corner_sensitivity: i32,
    pub tab_position: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            hotkey_mods: 1, // MOD_ALT
            hotkey_key: 90, // VK_Z
            start_with_windows: false,
            show_line_numbers: true,
            word_wrap: false,
            opacity: 1.0,
            font_name: "Consolas".into(),
            font_size: 12.0,
            tab_shortcuts: std::collections::HashMap::new(),
            reminder_minutes: 10,
            clipboard_collect: false,
            quick_copy: false,
            trigger_corner: false,
            trigger_corner_position: "右下".into(),
            trigger_corner_sensitivity: 8,
            tab_position: "Top".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    pub page_id: String,
    pub page_title: String,
    pub line: i32,
    pub snippet: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReminderEntry {
    pub page_id: String,
    pub text: String,
    pub time: String,
    pub triggered: bool,
}
