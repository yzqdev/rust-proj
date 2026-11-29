use serde::{Deserialize, Serialize};

/// 前端展示所需的视频信息，字段名统一 camelCase 以便 TypeScript 直接消费。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoInfo {
    /// douyin / kuaiShou
    pub platform: String,
    pub video_id: String,
    pub author_name: String,
    pub unique_id: String,
    pub author_avatar: String,
    pub title: String,
    pub cover: String,
    pub collect_count: i64,
    pub digg_count: i64,
    pub share_count: i64,
    pub comment_count: i64,
    pub view_count: i64,
    pub video_url: String,
    pub mp3_url: String,
    pub created_time: String,
    pub desc: String,
    pub duration: String,
    pub share_id: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub downloaded: u64,
    pub total: u64,
    pub percent: f64,
}
