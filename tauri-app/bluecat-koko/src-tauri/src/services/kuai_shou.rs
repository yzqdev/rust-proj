use crate::models::VideoInfo;
use crate::services::MOBILE_UA;
use chrono::{Local, TimeZone};
use regex::Regex;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use serde_json::Value;

fn header_map(pairs: &[(&str, &str)]) -> HeaderMap {
    let mut map = HeaderMap::new();
    for (key, value) in pairs {
        if let (Ok(name), Ok(val)) = (
            HeaderName::from_bytes(key.as_bytes()),
            HeaderValue::from_str(value),
        ) {
            map.insert(name, val);
        }
    }
    map
}

fn location_headers() -> HeaderMap {
    header_map(&[
        (
            "accept",
            "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,image/apng,*/*;q=0.8",
        ),
        ("accept-language", "zh-CN,zh;q=0.9"),
        ("cache-control", "no-cache"),
        ("connection", "keep-alive"),
        ("dnt", "1"),
        ("pragma", "no-cache"),
        ("sec-fetch-dest", "document"),
        ("sec-fetch-mode", "navigate"),
        ("sec-fetch-site", "none"),
        ("sec-fetch-user", "?1"),
        ("upgrade-insecure-requests", "1"),
        ("user-agent", MOBILE_UA),
        ("sec-ch-ua", "\"Chromium\";v=\"128\", \"Not;A=Brand\";v=\"24\", \"Google Chrome\";v=\"128\""),
        ("sec-ch-ua-mobile", "?1"),
        ("sec-ch-ua-platform", "\"Android\""),
    ])
}

fn video_info_headers() -> HeaderMap {
    header_map(&[
        (
            "accept",
            "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,image/apng,*/*;q=0.8",
        ),
        ("accept-language", "zh-CN,zh;q=0.9"),
        ("cache-control", "no-cache"),
        ("connection", "keep-alive"),
        (
            "cookie",
            "kpf=PC_WEB; clientid=3; did=web_5ee38d442bc5387e413eeeefc42ed4a2; didv=1734437469000; kpn=KUAISHOU_VISION",
        ),
        ("dnt", "1"),
        ("origin", "https://m.gifshow.com"),
        ("pragma", "no-cache"),
        ("sec-fetch-dest", "document"),
        ("sec-fetch-mode", "navigate"),
        ("sec-fetch-site", "none"),
        ("user-agent", MOBILE_UA),
        ("content-type", "application/json"),
        ("sec-ch-ua", "\"Chromium\";v=\"128\", \"Not;A=Brand\";v=\"24\", \"Google Chrome\";v=\"128\""),
        ("sec-ch-ua-mobile", "?1"),
        ("sec-ch-ua-platform", "\"Android\""),
    ])
}

/// 解析快手分享链接，先跟随跳转拿到真实短剧/视频地址，再请求移动端页面取 photo 数据。
pub async fn parse(http: &reqwest::Client, input: &str) -> Result<VideoInfo, String> {
    // 分享文本中可能带文案，提取第一个链接再请求。
    let link_re = Regex::new(r"https?://[^\s]+").expect("链接正则无效");
    let share_url = link_re
        .find(input)
        .map(|m| m.as_str().to_string())
        .ok_or_else(|| "未在分享文本中找到链接".to_string())?;

    log::info!("开始解析快手链接: {share_url}");
    let location_response = http
        .get(&share_url)
        .headers(location_headers())
        .send()
        .await
        .map_err(|e| format!("请求快手分享页失败: {e}"))?;

    if !location_response.status().is_success() {
        return Err(format!("快手分享页返回状态码 {}", location_response.status()));
    }

    let final_url = location_response.url().to_string();
    let video_request_url = final_url.replace(
        "https://www.kuaishou.com/short-video",
        "https://m.gifshow.com/fw/photo",
    );
    log::info!("快手视频页地址: {video_request_url}");

    let video_response = http
        .get(&video_request_url)
        .headers(video_info_headers())
        .send()
        .await
        .map_err(|e| format!("请求快手视频页失败: {e}"))?;

    if !video_response.status().is_success() {
        return Err(format!("快手视频页返回状态码 {}", video_response.status()));
    }

    let content = video_response
        .text()
        .await
        .map_err(|e| format!("读取快手视频页失败: {e}"))?;

    let re = Regex::new(r#"(?s)"photo":\s*(\{.*?\}),\s*"serialInfo""#)
        .expect("快手 photo 正则无效");
    let caps = re
        .captures(&content)
        .ok_or_else(|| "未匹配到快手视频数据，请检查分享链接是否有效".to_string())?;
    let json = format!("{{{}}}", &caps[1]);

    let photo: Value =
        serde_json::from_str(&json).map_err(|e| format!("解析快手数据失败: {e}"))?;

    build_video_info(&photo).ok_or_else(|| "快手视频数据缺少必要字段".to_string())
}

fn build_video_info(photo: &Value) -> Option<VideoInfo> {
    let manifest = photo.get("manifest").unwrap_or(&Value::Null);
    let video_url = first_url(photo.get("mainMvUrls"))?;
    let cover = first_url(photo.get("coverUrls")).unwrap_or_default();

    Some(VideoInfo {
        platform: "kuaiShou".into(),
        video_id: str_of(manifest.get("videoId")),
        author_name: str_of(photo.get("userName")),
        unique_id: str_of(manifest.get("videoId")),
        author_avatar: str_of(photo.get("headUrl")),
        title: str_of(photo.get("caption")),
        cover,
        collect_count: 0,
        digg_count: int_of(photo.get("likeCount")),
        share_count: int_of(photo.get("shareCount")),
        comment_count: int_of(photo.get("commentCount")),
        view_count: int_of(photo.get("viewCount")),
        video_url,
        mp3_url: String::new(),
        created_time: format_millis(int_of(photo.get("timestamp"))),
        desc: str_of(photo.get("caption")),
        duration: int_of(photo.get("duration")).to_string(),
        share_id: String::new(),
    })
}

fn first_url(node: Option<&Value>) -> Option<String> {
    node.and_then(|v| v.as_array())
        .and_then(|list| list.first())
        .and_then(|item| item.get("url"))
        .and_then(|url| url.as_str())
        .map(|s| s.to_string())
}

fn str_of(value: Option<&Value>) -> String {
    value.and_then(|v| v.as_str()).unwrap_or_default().to_string()
}

fn int_of(value: Option<&Value>) -> i64 {
    match value {
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0),
        Some(Value::String(s)) => s.parse().unwrap_or(0),
        _ => 0,
    }
}

fn format_millis(millis: i64) -> String {
    Local
        .timestamp_millis_opt(millis)
        .single()
        .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
        .unwrap_or_default()
}
