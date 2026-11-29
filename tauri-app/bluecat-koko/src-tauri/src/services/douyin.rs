use crate::models::VideoInfo;
use crate::services::MOBILE_UA;
use chrono::{Local, TimeZone};
use regex::Regex;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use serde_json::Value;
use std::time::Duration;

/// 抖音分享文本中提取链接，例如：
/// 6.17 05/18 ... https://v.douyin.com/ircqoExo/ 复制此链接，打开Dou音搜索
fn extract_url(text: &str) -> String {
    let re = Regex::new(r"https?://[^\s]+").expect("链接正则无效");
    re.find(text).map(|m| m.as_str().to_string()).unwrap_or_default()
}

fn headers() -> HeaderMap {
    let mut map = HeaderMap::new();
    let pairs: [(&str, &str); 15] = [
        ("user-agent", MOBILE_UA),
        ("sec-fetch-site", "same-origin"),
        ("sec-fetch-mode", "cors"),
        ("sec-fetch-dest", "empty"),
        ("sec-ch-ua-platform", "\"Android\""),
        ("sec-ch-ua-mobile", "?1"),
        ("sec-ch-ua", "\"Not=A?Brand\";v=\"99\", \"Chromium\";v=\"118\""),
        ("referer", "https://www.iesdouyin.com/"),
        ("priority", "u=1, i"),
        ("pragma", "no-cache"),
        ("accept-language", "zh-CN,zh;q=0.9,en;q=0.8"),
        (
            "accept",
            "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,image/apng,*/*;q=0.8",
        ),
        ("dnt", "1"),
        ("cache-control", "max-age=0"),
        ("upgrade-insecure-requests", "1"),
    ];
    for (key, value) in pairs {
        if let (Ok(name), Ok(val)) = (HeaderName::from_bytes(key.as_bytes()), HeaderValue::from_str(value)) {
            map.insert(name, val);
        }
    }
    map
}

/// 解析抖音分享链接，返回无水印视频信息。
pub async fn parse(http: &reqwest::Client, input: &str) -> Result<VideoInfo, String> {
    let raw_url = extract_url(input);
    if raw_url.is_empty() {
        return Err("未在分享文本中找到链接".into());
    }
    let share_id = raw_url
        .replace("https://v.douyin.com/", "")
        .replace("http://v.douyin.com/", "")
        .trim_end_matches('/')
        .to_string();
    // 网页版视频链接转换为分享页，分享页才包含 _ROUTER_DATA
    let url = raw_url.replace(
        "https://www.douyin.com/video/",
        "https://www.iesdouyin.com/share/video/",
    );

    log::info!("开始解析抖音链接: {url}");
    let router_re = Regex::new(r"(?s)window\._ROUTER_DATA\s*=\s*(\{.*\})\s*</script>")
        .expect("RouterData 正则无效");

    let mut last_error = String::from("抖音解析失败");
    for attempt in 1..=2 {
        let response = http
            .get(&url)
            .headers(headers())
            .send()
            .await
            .map_err(|e| format!("请求抖音页面失败: {e}"))?;

        if !response.status().is_success() {
            last_error = format!("抖音接口返回状态码 {}", response.status());
        } else {
            let content = response
                .text()
                .await
                .map_err(|e| format!("读取抖音页面失败: {e}"))?;

            if let Some(caps) = router_re.captures(&content) {
                if let Some(json) = caps.get(1) {
                    match serde_json::from_str::<Value>(json.as_str()) {
                        Ok(value) => {
                            if let Some(info) = build_video_info(&value, &share_id) {
                                return Ok(info);
                            }
                            last_error = "未找到视频数据，可能是抖音风控校验页".into();
                        }
                        Err(e) => last_error = format!("解析抖音数据失败: {e}"),
                    }
                }
            } else {
                last_error = "未匹配到抖音页面数据".into();
            }
        }

        log::warn!("抖音第 {attempt} 次解析失败: {last_error}");
        tokio::time::sleep(Duration::from_millis(600)).await;
    }

    Err(format!(
        "{last_error}，请稍后重试或更换链接（首次请求失败时通常会自动重试）"
    ))
}

fn build_video_info(root: &Value, share_id: &str) -> Option<VideoInfo> {
    let loader = root.get("loaderData")?;
    let video_info = loader
        .get("video_(id)/page")
        .and_then(|page| page.get("videoInfoRes"))
        .filter(|res| res.get("item_list").is_some())
        .or_else(|| {
            loader
                .get("note_(id)/page")
                .and_then(|page| page.get("videoInfoRes"))
        })?;

    let item = video_info.get("item_list")?.as_array()?.first()?;
    let author = item.get("author").unwrap_or(&Value::Null);
    let video = item.get("video").unwrap_or(&Value::Null);
    let stats = item.get("statistics").unwrap_or(&Value::Null);

    let play_url = video
        .get("play_addr")
        .and_then(url_list_first)
        .map(|url| url.replace("playwm", "play").replace("720p", "1080p"))
        .unwrap_or_default();
    if play_url.is_empty() {
        return None;
    }

    let unique_id = {
        let uid = str_of(author.get("unique_id"));
        if uid.is_empty() {
            str_of(author.get("short_id"))
        } else {
            uid
        }
    };

    Some(VideoInfo {
        platform: "douyin".into(),
        video_id: str_of(item.get("aweme_id")),
        author_name: str_of(author.get("nickname")),
        unique_id,
        author_avatar: author
            .get("avatar_thumb")
            .and_then(url_list_first)
            .unwrap_or_default(),
        title: str_of(author.get("signature")),
        cover: video
            .get("cover")
            .and_then(url_list_last)
            .unwrap_or_default(),
        collect_count: int_of(stats.get("collect_count")),
        digg_count: int_of(stats.get("digg_count")),
        share_count: int_of(stats.get("share_count")),
        comment_count: int_of(stats.get("comment_count")),
        view_count: int_of(stats.get("play_count")),
        video_url: play_url,
        mp3_url: String::new(),
        created_time: format_seconds(int_of(item.get("create_time"))),
        desc: str_of(item.get("desc")),
        duration: String::new(),
        share_id: share_id.to_string(),
    })
}

fn str_of(value: Option<&Value>) -> String {
    value
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string()
}

fn int_of(value: Option<&Value>) -> i64 {
    match value {
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0),
        Some(Value::String(s)) => s.parse().unwrap_or(0),
        _ => 0,
    }
}

fn url_list_first(node: &Value) -> Option<String> {
    node.get("url_list")
        .and_then(|list| list.as_array())
        .and_then(|list| list.first())
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}

fn url_list_last(node: &Value) -> Option<String> {
    node.get("url_list")
        .and_then(|list| list.as_array())
        .and_then(|list| list.last())
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}

fn format_seconds(seconds: i64) -> String {
    Local
        .timestamp_opt(seconds, 0)
        .single()
        .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
        .unwrap_or_default()
}
