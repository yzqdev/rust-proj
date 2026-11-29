//! services/home.rs —— 对应 Go services/home.go。
//! 库洛社区资讯/轮播图 + 内置首页背景。

use crate::services::network::post_form;
use crate::services::paths::{background_dir, posts_dir};
use crate::services::types::{HomeBanner, HomePost};
use std::collections::HashMap;

/// 首页资讯分类
pub fn home_post_category(s: &str) -> &'static str {
    match s {
        "news" => "news",
        "notice" => "notice",
        _ => "activity",
    }
}

fn category_type(category: &str) -> &'static str {
    match category {
        "activity" => "1",
        "news" => "2",
        "notice" => "3",
        _ => "1",
    }
}

fn post_cache(category: &str) -> std::path::PathBuf {
    posts_dir().join(format!("{category}.json"))
}

fn read_cache<T: serde::de::DeserializeOwned>(file: &std::path::Path) -> Option<T> {
    let data = std::fs::read(file).ok()?;
    serde_json::from_slice(&data).ok()
}

fn write_cache<T: serde::Serialize>(file: &std::path::Path, v: &T) {
    if let Ok(data) = serde_json::to_string_pretty(v) {
        let _ = std::fs::write(file, data);
    }
}

/// 内置首页背景图（由 UI 层注入，对应 Go go:embed resources/images/home-bg.jpg）
pub static BUNDLED_BACKGROUND: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/resources/home-bg.jpg"
));

#[derive(serde::Deserialize)]
struct EventListResp {
    #[serde(default)]
    code: i64,
    #[serde(default)]
    data: EventListData,
}

#[derive(serde::Deserialize, Default)]
struct EventListData {
    #[serde(default)]
    list: Vec<EventItem>,
}

#[derive(serde::Deserialize)]
struct EventItem {
    #[serde(default)]
    post_id: String,
    #[serde(default)]
    post_title: String,
    #[serde(default)]
    publish_time: i64,
    #[serde(default)]
    cover_url: String,
}

/// 库洛社区资讯（活动/新闻/公告），缓存到 Posts/{category}.json
pub fn get_posts(category: &str, refresh: bool) -> Vec<HomePost> {
    let cache = post_cache(category);
    if !refresh {
        if let Some(cached) = read_cache::<Vec<HomePost>>(&cache) {
            if !cached.is_empty() {
                return cached;
            }
        }
    }
    let mut headers = HashMap::new();
    headers.insert("source".to_string(), "h5".to_string());
    let mut form = HashMap::new();
    form.insert("eventType".to_string(), category_type(category).to_string());
    form.insert("gameId".to_string(), "3".to_string());
    form.insert("pageIndex".to_string(), "1".to_string());
    form.insert("pageSize".to_string(), "20".to_string());

    let mut err: Option<String> = None;
    let mut posts: Vec<HomePost> = Vec::new();
    match post_form::<EventListResp>(crate::services::constants::KURO_EVENT_API, &form, &headers) {
        Ok(payload) => {
            if payload.code != 200 {
                err = Some(format!("接口返回 {}", payload.code));
            } else {
                for item in payload.data.list {
                    if item.post_id.is_empty() {
                        continue;
                    }
                    let mut post = HomePost {
                        content: item.post_title,
                        jump_url: format!("https://www.kurobbs.com/mc/post/{}", item.post_id),
                        ..Default::default()
                    };
                    if item.publish_time > 0 {
                        post.time = chrono::DateTime::from_timestamp_millis(item.publish_time)
                            .map(|d| d.with_timezone(&chrono::Utc).format("%Y-%m-%d").to_string())
                            .unwrap_or_default();
                    }
                    if !item.cover_url.is_empty() {
                        post.cover_url = Some(item.cover_url);
                    }
                    posts.push(post);
                }
            }
        }
        Err(e) => err = Some(e),
    }
    if let Some(e) = err {
        crate::log_warnf!("home", "获取{}失败: {}", category, e);
        if let Some(cached) = read_cache::<Vec<HomePost>>(&cache) {
            return cached;
        }
        return Vec::new();
    }
    write_cache(&cache, &posts);
    posts
}

#[derive(serde::Deserialize)]
struct BannerResp {
    #[serde(default)]
    code: i64,
    #[serde(default)]
    data: Vec<BannerItem>,
}

#[derive(serde::Deserialize)]
struct BannerItem {
    #[serde(default)]
    url: String,
    #[serde(default)]
    post_id: String,
    #[serde(default)]
    title: String,
}

/// 库洛社区轮播图
pub fn get_banners(refresh: bool) -> Vec<HomeBanner> {
    let cache = posts_dir().join("banner.json");
    if !refresh {
        if let Some(cached) = read_cache::<Vec<HomeBanner>>(&cache) {
            if !cached.is_empty() {
                return cached;
            }
        }
    }
    let mut headers = HashMap::new();
    headers.insert("source".to_string(), "h5".to_string());
    headers.insert("version".to_string(), "1.7.3".to_string());
    let mut form = HashMap::new();
    form.insert("forumId".to_string(), "0".to_string());
    form.insert("gameId".to_string(), "3".to_string());

    let mut err: Option<String> = None;
    let mut banners: Vec<HomeBanner> = Vec::new();
    match post_form::<BannerResp>(crate::services::constants::KURO_BANNER_API, &form, &headers) {
        Ok(payload) => {
            if payload.code != 200 {
                err = Some(format!("接口返回 {}", payload.code));
            } else {
                for item in payload.data {
                    if item.url.is_empty() {
                        continue;
                    }
                    let mut banner = HomeBanner {
                        title: item.title,
                        cover_url: item.url,
                        jump_url: String::new(),
                    };
                    if !item.post_id.is_empty() {
                        banner.jump_url = format!("https://www.kurobbs.com/mc/post/{}", item.post_id);
                    }
                    banners.push(banner);
                }
            }
        }
        Err(e) => err = Some(e),
    }
    if let Some(e) = err {
        crate::log_warnf!("home", "获取轮播图失败: {}", e);
        if let Some(cached) = read_cache::<Vec<HomeBanner>>(&cache) {
            return cached;
        }
        return Vec::new();
    }
    write_cache(&cache, &banners);
    banners
}

/// 首页背景：使用内置静态图，彻底摆脱失效的在线 CDN。
/// 内置资源复制到数据目录 Background/home_1.jpg 后由 UI 层加载。
/// 返回 (数据目录内路径, 是否成功)。
pub fn ensure_background(_refresh: bool) -> (String, bool) {
    let image = background_dir().join("home_1.jpg");
    let path_str = image.to_string_lossy().into_owned();
    if std::fs::write(&image, BUNDLED_BACKGROUND).is_err() {
        crate::log_warnf!("home", "加载内置背景失败: 写入失败");
        if image.exists() {
            return (path_str, true);
        }
        return (String::new(), false);
    }
    (path_str, true)
}

/// 首页改用内置静态背景图，不再播放在线背景视频
pub fn ensure_video() -> (String, bool) {
    (String::new(), true)
}
