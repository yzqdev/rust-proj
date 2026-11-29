//! services/gacha.rs —— 对应 Go services/gacha.go。
//! 日志解码、抽卡链接解析、SourceData 合并、拉取（可取消）、WWGF 导入导出、UID 概览。

use crate::services::constants::{card_pools, GACHA_API_URL, STANDARD_FIVE_STAR_NAMES};
use crate::services::database;
use crate::services::paths::{ensure_directories, link_dir, records_dir};
use crate::services::types::{
    GachaRecordRow, GachaUrlEntry, SourceData, SourceGachaRecord, SourceRecord, UidSummary, WwgfData,
    WwgfInfo, WwgfRecord,
};
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};
use tokio_util::sync::CancellationToken;

/** 抽卡链接正则（与原项目一致；不支持前瞻，用字符类等价实现到引号/大括号为止） */
static GACHA_URL_PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"https://aki-gm-resources\.aki-game\.com/aki/gacha/index\.html#/record\?[^"{}]*"#).unwrap()
});

static FETCH_CANCELS: LazyLock<Mutex<HashMap<String, CancellationToken>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/** XOR 解码游戏日志（逐字节迁移自 WaveHelper.ProcessFile） */
fn decode_log(file_path: &std::path::Path) -> Result<String, String> {
    let mut buffer = std::fs::read(file_path).map_err(|e| e.to_string())?;
    for item in buffer.iter_mut() {
        let v = *item;
        if ((v as i32) & 0x0F) % 2 == 1 {
            *item = v ^ 0xA5;
        } else {
            *item = v ^ 0xEF;
        }
    }
    Ok(String::from_utf8_lossy(&buffer).into_owned())
}

fn parse_url_parameters(url: &str) -> HashMap<String, String> {
    let fragment = url.split_once('#').map(|(_, f)| f).unwrap_or("");
    let query = fragment.split_once('?').map(|(_, q)| q).unwrap_or("");
    let mut result = HashMap::new();
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (key, value) = match pair.split_once('=') {
            Some((k, v)) => (k, v),
            None => (pair, ""),
        };
        // Go 版 urlDecode 仅替换 %20
        result.insert(key.to_string(), value.replace("%20", " "));
    }
    result
}

/// 从游戏目录推导日志并提取全部 UID 的抽卡链接
pub fn parse_urls_from_log(game_path: &str) -> Vec<GachaUrlEntry> {
    let log_path = crate::services::paths::game_log_path(game_path);
    if !log_path.exists() {
        return Vec::new();
    }
    let text = match decode_log(&log_path) {
        Ok(t) => t,
        Err(_) => return Vec::new(),
    };
    let matches: Vec<&str> = GACHA_URL_PATTERN.find_iter(&text).map(|m| m.as_str()).collect();
    let mut result = Vec::new();
    let mut seen = HashSet::new();
    // 从后往前（新链接优先），与原版一致
    for url in matches.iter().rev() {
        let params = parse_url_parameters(url);
        let player_id = params.get("player_id").cloned().unwrap_or_default();
        if player_id.is_empty() || seen.contains(&player_id) {
            continue;
        }
        seen.insert(player_id.clone());
        result.push(GachaUrlEntry {
            gacha_link: url.to_string(),
            player_id,
            gacha_id: params.get("gacha_id").cloned().unwrap_or_default(),
            card_pool_type: params.get("gacha_type").cloned().unwrap_or_default(),
            resources_id: params.get("resources_id").cloned().unwrap_or_default(),
            server_id: params.get("svr_id").cloned().unwrap_or_default(),
            language_code: params.get("lang").cloned().unwrap_or_default(),
            record_id: params.get("record_id").cloned().unwrap_or_default(),
        });
    }
    result
}

fn link_file(uid: &str) -> PathBuf {
    link_dir().join(format!("{uid}.json"))
}
fn record_file(uid: &str) -> PathBuf {
    records_dir().join(format!("{uid}.json"))
}

/// 保存抽卡链接（同 UID 的已有条目先剔除）
pub fn save_url(uid: &str, entry: &GachaUrlEntry) {
    let _ = std::fs::create_dir_all(link_dir());
    let existing = load_links(uid);
    let mut filtered: Vec<GachaUrlEntry> = existing
        .into_iter()
        .filter(|e| e.player_id != entry.player_id)
        .collect();
    filtered.push(entry.clone());
    if let Ok(data) = serde_json::to_string_pretty(&filtered) {
        let _ = std::fs::write(link_file(uid), data);
    }
}

pub fn delete_url(uid: &str) {
    let _ = std::fs::remove_file(link_file(uid));
}

pub fn load_links(uid: &str) -> Vec<GachaUrlEntry> {
    let Ok(data) = std::fs::read(link_file(uid)) else {
        return Vec::new();
    };
    serde_json::from_slice(&data).unwrap_or_default()
}

/// 复制该 UID 的第一条抽卡链接
pub fn copy_url(uid: &str) -> Result<String, String> {
    let links = load_links(uid);
    if links.is_empty() {
        return Err("未找到该 UID 的抽卡链接".into());
    }
    Ok(links[0].gacha_link.clone())
}

/// 读取本地 SourceData JSON（损坏时返回空结构）
pub fn load_source_data(uid: &str) -> SourceData {
    let mut out = SourceData {
        info: crate::services::types::SourceDataInfo { uid: uid.to_string() },
        list: Vec::new(),
    };
    let Ok(data) = std::fs::read(record_file(uid)) else {
        return out;
    };
    let Ok(parsed) = serde_json::from_slice::<SourceData>(&data) else {
        return out;
    };
    if parsed.info.uid != uid {
        return out;
    }
    let mut parsed = parsed;
    for i in 0..parsed.list.len() {
        let pool_id = parsed.list[i].card_pool_id;
        ensure_record_ids(&mut parsed.list[i].records, pool_id);
    }
    out.list = parsed.list;
    out
}

fn save_source_data(data: &SourceData) {
    let _ = std::fs::create_dir_all(records_dir());
    if let Ok(out) = serde_json::to_string_pretty(data) {
        let _ = std::fs::write(record_file(&data.info.uid), out);
    }
}

/// "2006-01-02 15:04:05" / RFC3339 → 秒级时间戳；解析失败用当前时间
pub fn to_timestamp(time_str: &str) -> i64 {
    use chrono::{Local, TimeZone};
    let fallback = || Local::now().timestamp();
    let layouts = ["%Y-%m-%d %H:%M:%S", "%Y-%m-%dT%H:%M:%S"];
    for layout in layouts {
        if let Ok(dt) = chrono::NaiveDateTime::parse_from_str(time_str, layout) {
            return Local
                .from_local_datetime(&dt)
                .single()
                .map(|d| d.timestamp())
                .unwrap_or_else(fallback);
        }
    }
    // RFC3339（带时区）：绝对时间戳
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(time_str) {
        return dt.timestamp();
    }
    // 日期布局（当天 00:00 本地）
    if let Ok(d) = chrono::NaiveDate::parse_from_str(time_str, "%Y-%m-%d") {
        if let Some(dt) = d.and_hms_opt(0, 0, 0) {
            return Local
                .from_local_datetime(&dt)
                .single()
                .map(|x| x.timestamp())
                .unwrap_or_else(fallback);
        }
    }
    fallback()
}

/// 与 GachaCommon.GenerateUniqueId 完全一致：时间戳10位 + 卡池4位 + 000 + 抽序2位
pub fn generate_unique_id(timestamp: i64, card_pool_id: i64, draw_number: i64) -> String {
    format!("{timestamp:010}{card_pool_id:04}000{draw_number:02}")
}

/// 补齐缺失的记录 ID（同秒最多 10 抽序号，倒序分配；与 Go 版逐行一致）
pub fn ensure_record_ids(records: &mut Vec<SourceGachaRecord>, card_pool_id: i64) {
    let mut counters: HashMap<i64, i64> = HashMap::new();
    for idx in 0..records.len() {
        if !records[idx].id.is_empty() {
            continue;
        }
        let ts = to_timestamp(&records[idx].time);
        if !counters.contains_key(&ts) {
            let mut count = 0i64;
            for r in records.iter() {
                if to_timestamp(&r.time) == ts {
                    count += 1;
                }
            }
            if count > 10 {
                count = 10;
            }
            counters.insert(ts, count);
        }
        let mut draw = *counters.get(&ts).unwrap();
        if draw < 1 {
            draw = 1;
        }
        counters.insert(ts, draw - 1);
        records[idx].id = generate_unique_id(ts, card_pool_id, draw);
        records[idx].card_pool_type = None;
    }
}

/// 合并卡池分组记录（按 ID 去重，倒序排列）
pub fn merge_records(existing: &[SourceRecord], incoming: Vec<SourceRecord>) -> Vec<SourceRecord> {
    let mut by_pool: HashMap<i64, SourceRecord> = HashMap::new();
    let mut order: Vec<i64> = Vec::new();
    for g in existing {
        by_pool.insert(g.card_pool_id, g.clone());
        order.push(g.card_pool_id);
    }
    for g in incoming {
        let target = match by_pool.get_mut(&g.card_pool_id) {
            Some(t) => t,
            None => {
                let t = SourceRecord {
                    card_pool_id: g.card_pool_id,
                    card_pool_type: String::new(),
                    records: Vec::new(),
                };
                by_pool.insert(g.card_pool_id, t);
                order.push(g.card_pool_id);
                by_pool.get_mut(&g.card_pool_id).unwrap()
            }
        };
        let seen: HashSet<String> = target.records.iter().map(|r| r.id.clone()).collect();
        for r in &g.records {
            if !seen.contains(&r.id) {
                target.records.push(r.clone());
            }
        }
        if target.card_pool_type.is_empty() {
            target.card_pool_type = g.card_pool_type.clone();
        }
    }
    let mut out: Vec<SourceRecord> = Vec::new();
    for id in &order {
        if let Some(g) = by_pool.get_mut(id) {
            // 倒序排列（ID 字符串降序）
            g.records.sort_by(|a, b| b.id.cmp(&a.id));
            out.push(g.clone());
        }
    }
    out.sort_by_key(|g| g.card_pool_id);
    out
}

fn to_db_rows(uid: &str, data: &SourceData) -> Vec<GachaRecordRow> {
    let mut rows = Vec::new();
    for group in &data.list {
        for record in &group.records {
            rows.push(GachaRecordRow {
                id: record.id.clone(),
                uid: uid.to_string(),
                card_pool_id: group.card_pool_id,
                card_pool_type: group.card_pool_type.clone(),
                resource_id: record.resource_id,
                quality_level: record.quality_level,
                resource_type: record.resource_type.clone(),
                name: record.name.clone(),
                count: record.count,
                time: record.time.clone(),
            });
        }
    }
    rows
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct FetchResult {
    pub count: i64,
}

/// 拉取并合并抽卡记录；force 时备份并完全覆盖
pub fn fetch_records(
    uid: &str,
    force: bool,
    on_progress: &dyn Fn(i64, i64),
    token: CancellationToken,
) -> Result<FetchResult, String> {
    FETCH_CANCELS.lock().unwrap().insert(uid.to_string(), token.clone());
    let result = fetch_records_inner(uid, force, on_progress, token);
    FETCH_CANCELS.lock().unwrap().remove(&uid.to_string());
    result
}

fn fetch_records_inner(
    uid: &str,
    force: bool,
    on_progress: &dyn Fn(i64, i64),
    token: CancellationToken,
) -> Result<FetchResult, String> {
    let links = load_links(uid);
    if links.is_empty() {
        return Err("未找到保存的UID数据文件，请先保存抽卡URL。".into());
    }
    let mut existing = load_source_data(uid);
    if force {
        existing = SourceData {
            info: crate::services::types::SourceDataInfo { uid: uid.to_string() },
            list: Vec::new(),
        };
    }
    let mut incoming: Vec<SourceRecord> = Vec::new();
    let pools = card_pools();
    let total = (links.len() * pools.len()) as i64;
    let mut done: i64 = 0;

    for link in &links {
        for pool in &pools {
            if token.is_cancelled() {
                return Err("已取消拉取".into());
            }
            let payload = serde_json::json!({
                "playerId": link.player_id,
                "cardPoolId": link.resources_id,
                "cardPoolType": pool.card_pool_id,
                "serverId": link.server_id,
                "languageCode": link.language_code,
                "recordId": link.record_id,
            });
            #[derive(serde::Deserialize)]
            struct GachaResp {
                #[serde(default)]
                code: i64,
                #[serde(default)]
                data: Option<Vec<SourceGachaRecord>>,
            }
            let response: GachaResp = crate::services::network::post_json(GACHA_API_URL, &payload)?;
            if response.code != 0 {
                return Err("抽卡链接已经失效".into());
            }
            let mut records = response.data.unwrap_or_default();
            ensure_record_ids(&mut records, pool.card_pool_id);
            incoming.push(SourceRecord {
                card_pool_id: pool.card_pool_id,
                card_pool_type: pool.card_pool_type.to_string(),
                records,
            });
            done += 1;
            on_progress(done, total);
        }
    }

    let merged = merge_records(&existing.list, incoming);
    let full = SourceData {
        info: crate::services::types::SourceDataInfo { uid: uid.to_string() },
        list: merged,
    };
    if force {
        let _ = database::backup_database();
        database::delete_records_by_uid(uid);
    }
    let rows = to_db_rows(uid, &full);
    database::upsert_records(&rows);
    save_source_data(&full);
    crate::log_infof!("gacha", "拉取抽卡记录完成 uid={} force={} count={}", uid, force, rows.len());
    Ok(FetchResult { count: rows.len() as i64 })
}

/// 取消正在进行的拉取
pub fn cancel_fetch() {
    let mut map = FETCH_CANCELS.lock().unwrap();
    for (_, cancel) in map.drain() {
        cancel.cancel();
    }
    crate::services::hub::wait(crate::services::types::WaitPayload { visible: false, ..Default::default() });
}

/// WWGF v0.1b 导入并合并
pub fn import_wwgf(file_path: &str) -> Result<(String, i64, i64), String> {
    let data = std::fs::read(file_path).map_err(|e| e.to_string())?;
    let wwgf: WwgfData =
        serde_json::from_slice(&data).map_err(|e| format!("WWGF 文件格式错误：{e}"))?;
    if wwgf.info.uid.is_empty() {
        return Err("WWGF 文件格式错误：缺少 UID".into());
    }
    let uid = wwgf.info.uid.clone();
    let mut existing = load_source_data(&uid);
    let mut existing_ids: HashSet<String> = HashSet::new();
    for g in &existing.list {
        for r in &g.records {
            existing_ids.insert(r.id.clone());
        }
    }
    let mut incoming: Vec<SourceRecord> = Vec::new();
    let (mut imported, mut skipped) = (0i64, 0i64);
    for record in &wwgf.list {
        if existing_ids.contains(&record.id) {
            skipped += 1;
            continue;
        }
        let Ok(pool_id) = record.gacha_id.parse::<i64>() else {
            skipped += 1;
            continue;
        };
        let mut pool_type = record.gacha_type.clone();
        for p in card_pools() {
            if p.card_pool_id == pool_id {
                pool_type = p.card_pool_type.to_string();
            }
        }
        let item_id = record.item_id.parse::<i64>().unwrap_or(0);
        let rank = record.rank_type.parse::<i64>().unwrap_or(0);
        let mut count = record.count.parse::<i64>().unwrap_or(0);
        if count < 1 {
            count = 1;
        }
        incoming.push(SourceRecord {
            card_pool_id: pool_id,
            card_pool_type: pool_type,
            records: vec![SourceGachaRecord {
                id: record.id.clone(),
                resource_id: item_id,
                quality_level: rank,
                resource_type: record.item_type.clone(),
                name: record.name.clone(),
                count,
                time: record.time.clone(),
                card_pool_type: None,
            }],
        });
        existing_ids.insert(record.id.clone());
        imported += 1;
    }
    let merged = merge_records(&existing.list, incoming);
    existing.list = merged;
    save_source_data(&existing);
    database::upsert_records(&to_db_rows(&uid, &existing));
    Ok((uid, imported, skipped))
}

fn build_wwgf_output(uid: &str, source: &SourceData) -> WwgfData {
    let mut list: Vec<WwgfRecord> = Vec::new();
    let mut groups: Vec<SourceRecord> = source.list.clone();
    groups.sort_by_key(|g| g.card_pool_id);
    for group in &groups {
        let mut records = group.records.clone();
        records.sort_by(|a, b| a.time.cmp(&b.time));
        for record in &records {
            list.push(WwgfRecord {
                gacha_id: format!("{:04}", group.card_pool_id),
                gacha_type: group.card_pool_type.clone(),
                item_id: record.resource_id.to_string(),
                count: record.count.to_string(),
                time: record.time.clone(),
                name: record.name.clone(),
                item_type: record.resource_type.clone(),
                rank_type: record.quality_level.to_string(),
                id: record.id.clone(),
            });
        }
    }
    let ts = chrono::Local::now().timestamp();
    let mut output = WwgfData {
        info: WwgfInfo {
            uid: uid.to_string(),
            lang: Some("zh-cn".into()),
            region_time_zone: Some(8),
            export_timestamp: Some(ts),
            export_app: Some("GachaTool".into()),
            export_app_version: Some("1.0.0".into()),
            wwgf_version: Some("v0.1b".into()),
        },
        list,
    };
    output.list.sort_by(|a, b| {
        if a.gacha_id != b.gacha_id {
            a.gacha_id.cmp(&b.gacha_id)
        } else {
            b.id.cmp(&a.id)
        }
    });
    output
}

/// 导出 WWGF v0.1b
pub fn export_wwgf(uid: &str, file_path: &str) -> Result<(), String> {
    let source = load_source_data(uid);
    let output = build_wwgf_output(uid, &source);
    let out = serde_json::to_string_pretty(&output).map_err(|e| e.to_string())?;
    std::fs::write(file_path, out).map_err(|e| e.to_string())
}

/// 清空某 UID 的记录（可选同时清链接）
pub fn clear_records(uid: &str, clear_link: bool) {
    database::delete_records_by_uid(uid);
    let _ = std::fs::remove_file(record_file(uid));
    if clear_link {
        delete_url(uid);
    }
}

/// UID 概览（数据库 + 本地 JSON 汇总）
pub fn list_uid_summaries() -> Vec<UidSummary> {
    let mut uid_list: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for uid in database::list_uids() {
        if seen.insert(uid.clone()) {
            uid_list.push(uid);
        }
    }
    ensure_directories();
    if let Ok(entries) = std::fs::read_dir(records_dir()) {
        let mut names: Vec<String> = entries
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".json") && n != "Backup")
            .map(|n| n.trim_end_matches(".json").to_string())
            .collect();
        names.sort();
        for uid in names {
            if seen.insert(uid.clone()) {
                uid_list.push(uid);
            }
        }
    }
    let mut out: Vec<UidSummary> = Vec::new();
    for uid in &uid_list {
        let records = database::get_all_records_by_uid(uid);
        let mut latest = String::new();
        for r in &records {
            if r.time > latest {
                latest = r.time.clone();
            }
        }
        if latest.is_empty() {
            for g in load_source_data(uid).list {
                for r in g.records {
                    if r.time > latest {
                        latest = r.time.clone();
                    }
                }
            }
        }
        let mut record_count = database::count_by_uid(uid);
        if record_count == 0 {
            record_count = records.len() as i64;
        }
        let summary = UidSummary {
            uid: uid.clone(),
            record_count,
            latest_time: if latest.is_empty() { None } else { Some(latest) },
            link_saved: !load_links(uid).is_empty(),
        };
        out.push(summary);
    }
    out.sort_by(|a, b| b.record_count.cmp(&a.record_count));
    out
}

/// 判断常驻五星（歪判定用）
pub fn is_standard_five_star(name: &str) -> bool {
    STANDARD_FIVE_STAR_NAMES.contains(&name)
}

/// 注册取消令牌（供 ipc 层创建任务）
#[allow(dead_code)]
pub fn new_cancel_token() -> CancellationToken {
    CancellationToken::new()
}
