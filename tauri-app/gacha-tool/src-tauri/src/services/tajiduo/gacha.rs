//! tajiduo/gacha.rs —— 对应 Go services/tajiduo_gacha.go。
//! 异环官方抽卡响应归一化（移植自 nte-assistant/core/gacha.py）。
//!
//! 口径（官方数据，非逐抽流水）：
//! - drawCount = 卡池累计抽数；明细 rareCount = 本次出货距上次出货所用抽数。
//! - cumulative 按 timeStamp 升序对 rareCount 做前缀和。
//! - time 字段恒为抓取当天，不可当出货日期；出货时间一律用 timeStamp(ms)。
//! - charid 只有物品 ID，中文名来自官方 characters 字典，缺失则显示 ID 并标记。
//! - 官方疑有约 180 天滚动期：明细和 < drawCount 时 coverage<1，需提示。

use chrono::{Local, TimeZone};
use std::collections::HashMap;

/// 归一化后的单条出货明细
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NormalizedDraw {
    pub item_id: String,
    pub name: String,
    pub name_source: String, // api / none
    pub draws: i64,
    pub cumulative: i64,
    pub ts: i64,
    pub time: String,
    pub lucky_type: serde_json::Value,
    pub pity_max: i64,
    pub pity_pct: Option<f64>,
    pub near_pity: bool,
}

/// 归一化后的物品聚合
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NormalizedItem {
    pub item_id: String,
    pub name: String,
    pub name_source: String,
    pub times: i64,
    pub total_draws: i64,
    pub max_draws: i64,
    pub min_draws: i64,
    pub avg_draws: f64,
    pub last_ts: i64,
    pub last_time: String,
    pub first_ts: i64,
    pub first_time: String,
}

/// 归一化后的卡池
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NormalizedPool {
    pub tab: String,
    pub draw_count: i64,
    pub rare_count: i64,
    pub average: f64,
    pub pity_max: i64,
    pub detail_count: i64,
    pub draw_sum: i64,
    pub draw_consistent: bool,
    pub coverage: f64,
    pub items: Vec<NormalizedItem>,
    pub details: Vec<NormalizedDraw>,
    #[serde(skip_serializing_if = "is_zero")]
    pub historical_only_count: i64,
}

fn is_zero(v: &i64) -> bool {
    *v == 0
}

/// 归一化后的账号抽卡全量
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NormalizedGacha {
    pub role_id: String,
    pub role_name: String,
    pub level: i64,
    pub luck_title: String,
    pub total_draw: i64,
    pub total_rare: i64,
    pub total_detail: i64,
    pub pools: Vec<NormalizedPool>,
    pub fetched_at: i64,
}

/// Go asInt：bool 视为无效；字符串尝试解析整数（截断语义 Sscanf %d）
fn as_int(v: &serde_json::Value, def: i64) -> i64 {
    match v {
        serde_json::Value::Bool(_) => def,
        serde_json::Value::Number(n) => n.as_f64().map(|f| f.trunc() as i64).unwrap_or(def),
        serde_json::Value::String(s) => {
            // Go fmt.Sscanf("%d") 解析前导整数
            let num: String = s
                .trim()
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '-')
                .collect();
            if let Ok(n) = num.parse::<i64>() {
                n
            } else {
                // 尝试截断小数
                s.trim()
                    .split('.')
                    .next()
                    .and_then(|p| p.parse::<i64>().ok())
                    .unwrap_or(def)
            }
        }
        _ => def,
    }
}

/// Go asFloat：bool 视为无效；字符串尝试解析
fn as_float(v: &serde_json::Value, def: f64) -> f64 {
    match v {
        serde_json::Value::Bool(_) => def,
        serde_json::Value::Number(n) => n.as_f64().unwrap_or(def),
        serde_json::Value::String(s) => {
            let t = s.trim().split(|c: char| c == ' ' || c == '\t').next().unwrap_or("");
            t.parse::<f64>().unwrap_or(def)
        }
        _ => def,
    }
}

fn ts_millis(v: &serde_json::Value) -> i64 {
    let n = as_int(v, 0);
    if n <= 0 {
        return 0;
    }
    if n < 1_000_000_000_000 {
        return n * 1000;
    }
    n
}

fn ts_text(ms: i64) -> String {
    if ms == 0 {
        return "时间未知".into();
    }
    Local
        .timestamp_millis_opt(ms)
        .single()
        .map(|d| d.format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_else(|| "时间未知".into())
}

fn payload_string(p: &serde_json::Value, key: &str) -> String {
    if let Some(s) = p.get(key).and_then(|v| v.as_str()) {
        return s.to_string();
    }
    String::new()
}

fn name_of(item_id: &str, names: &HashMap<String, String>) -> (String, &'static str) {
    match names.get(item_id) {
        Some(n) => (n.clone(), "api"),
        None => (item_id.to_string(), "none"),
    }
}

fn normalize_pool(raw: &serde_json::Value, names: &HashMap<String, String>) -> NormalizedPool {
    let pool = raw;
    let mut tab = "未知卡池".to_string();
    let tab_str = payload_string(pool, "tab");
    if !tab_str.is_empty() {
        tab = tab_str;
    }
    let draw_count = as_int(pool.get("drawCount").unwrap_or(&serde_json::Value::Null), 0);
    let rare_count = as_int(pool.get("rareCount").unwrap_or(&serde_json::Value::Null), 0);
    let pity_max = as_int(pool.get("m").unwrap_or(&serde_json::Value::Null), 0);
    let mut average = as_float(pool.get("average").unwrap_or(&serde_json::Value::Null), 0.0);
    if average == 0.0 && rare_count > 0 {
        average = ((draw_count as f64 / rare_count as f64 * 10.0).round()) / 10.0;
    }

    let empty = Vec::new();
    let raw_details = pool.get("details").and_then(|d| d.as_array()).unwrap_or(&empty);
    struct Indexed {
        d: serde_json::Value,
        idx: usize,
        ms: i64,
    }
    let mut ordered: Vec<Indexed> = Vec::with_capacity(raw_details.len());
    for (idx, d) in raw_details.iter().enumerate() {
        let mut ms = ts_millis(d.get("timeStamp").unwrap_or(&serde_json::Value::Null));
        if ms == 0 {
            ms = i64::MAX;
        }
        ordered.push(Indexed { d: d.clone(), idx, ms });
    }
    ordered.sort_by(|a, b| {
        if a.ms != b.ms {
            a.ms.cmp(&b.ms)
        } else {
            a.idx.cmp(&b.idx)
        }
    });
    let mut running = 0i64;
    let mut details: Vec<NormalizedDraw> = Vec::with_capacity(ordered.len());
    for item in &ordered {
        let draws = as_int(item.d.get("rareCount").unwrap_or(&serde_json::Value::Null), 0);
        running += draws;
        let ms = ts_millis(item.d.get("timeStamp").unwrap_or(&serde_json::Value::Null));
        let item_id = payload_string(&item.d, "charid");
        let (name, source) = name_of(&item_id, names);
        let mut draw = NormalizedDraw {
            item_id,
            name,
            name_source: source.to_string(),
            draws,
            cumulative: running,
            ts: ms,
            time: ts_text(ms),
            lucky_type: item.d.get("luckyType").cloned().unwrap_or(serde_json::Value::Null),
            pity_max,
            ..Default::default()
        };
        if pity_max > 0 {
            let pct = ((draws as f64 / pity_max as f64 * 1000.0).round() / 10.0).min(100.0);
            draw.pity_pct = Some(pct);
            draw.near_pity = draws as f64 >= pity_max as f64 * 0.8;
        }
        details.push(draw);
    }
    // reverse：最新的在前
    details.reverse();

    let mut grouped: std::collections::HashMap<String, NormalizedItem> = std::collections::HashMap::new();
    let mut item_order: Vec<String> = Vec::new();
    for d in &details {
        if !grouped.contains_key(&d.item_id) {
            grouped.insert(
                d.item_id.clone(),
                NormalizedItem {
                    item_id: d.item_id.clone(),
                    name: d.name.clone(),
                    name_source: d.name_source.clone(),
                    min_draws: d.draws,
                    ..Default::default()
                },
            );
            item_order.push(d.item_id.clone());
        }
        let g = grouped.get_mut(&d.item_id).unwrap();
        g.times += 1;
        g.total_draws += d.draws;
        if d.draws > g.max_draws {
            g.max_draws = d.draws;
        }
        if d.draws < g.min_draws {
            g.min_draws = d.draws;
        }
        if d.ts >= g.last_ts {
            g.last_ts = d.ts;
            g.last_time = d.time.clone();
        }
        if g.first_ts == 0 || (d.ts > 0 && d.ts <= g.first_ts) {
            g.first_ts = d.ts;
            g.first_time = d.time.clone();
        }
    }
    let mut items: Vec<NormalizedItem> = item_order
        .iter()
        .filter_map(|id| grouped.get(id).cloned())
        .collect();
    items.sort_by(|a, b| {
        if a.total_draws != b.total_draws {
            b.total_draws.cmp(&a.total_draws)
        } else if a.times != b.times {
            b.times.cmp(&a.times)
        } else {
            a.item_id.cmp(&b.item_id)
        }
    });
    for i in 0..items.len() {
        if items[i].times > 0 {
            items[i].avg_draws =
                ((items[i].total_draws as f64 / items[i].times as f64 * 10.0).round()) / 10.0;
        }
    }
    let draw_sum: i64 = details.iter().map(|d| d.draws).sum();
    let coverage = if draw_count > 0 {
        ((draw_sum as f64 / draw_count as f64) * 1000.0).round() / 1000.0
    } else {
        1.0
    };
    NormalizedPool {
        tab,
        draw_count,
        rare_count,
        average,
        pity_max,
        detail_count: details.len() as i64,
        draw_sum,
        draw_consistent: draw_sum == draw_count,
        coverage,
        items,
        details,
        historical_only_count: 0,
    }
}

/// 把官方 gacha.data 归一化成展示结构
pub fn normalize_gacha(
    data: &serde_json::Value,
    names: &HashMap<String, String>,
    fetched_at: i64,
) -> NormalizedGacha {
    let empty = Vec::new();
    let raw_pools = data
        .get("gachaDetails")
        .and_then(|v| v.as_array())
        .unwrap_or(&empty);
    let mut pools: Vec<NormalizedPool> = raw_pools.iter().map(|p| normalize_pool(p, names)).collect();
    if pools.is_empty() {
        pools = Vec::new();
    }
    let sum_pool = |f: &dyn Fn(&NormalizedPool) -> i64| -> i64 { pools.iter().map(|p| f(p)).sum() };
    NormalizedGacha {
        role_id: payload_string(data, "roleid"),
        role_name: payload_string(data, "rolename"),
        level: as_int(data.get("lev").unwrap_or(&serde_json::Value::Null), 0),
        luck_title: payload_string(data, "luckTitle"),
        total_draw: sum_pool(&|p| p.draw_count),
        total_rare: sum_pool(&|p| p.rare_count),
        total_detail: sum_pool(&|p| p.detail_count),
        pools,
        fetched_at,
    }
}
