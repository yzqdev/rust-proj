//! services/stats.rs —— 对应 Go services/stats.go。
//! 算法逐行迁移自 WaveTools/ViewModels/GachaPanelViewModel.cs：
//! CalculateIntervals / CalculateCount / UpdateLuckAnalysis / NormalCdf。
//! 不要改用"更合理"的公式，否则与原项目结果不一致。

use crate::services::constants::{card_pools, LUCK_AVERAGE, LUCK_INDEX_DIVISOR, LUCK_STD_DEV, TIER_COMMENTS};
use crate::services::database;
use crate::services::gacha::is_standard_five_star;
use crate::services::types::{
    FiveStarDetail, GachaRecordRow, GachaStatistics, LuckAnalysis, RecordQuery,
};
use rand::Rng as _;
use std::collections::HashMap;

/** Abramowitz-Stegun 7.1.26 正态 CDF 近似 */
fn normal_cdf(z: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.2316419 * z.abs());
    let poly = t
        * (0.319381530
            + t * (-0.356563782 + t * (1.781477937 + t * (-1.821255978 + t * 1.330274429))));
    let half = 1.0 - (-z * z / 2.0).exp() / (2.0 * std::f64::consts::PI).sqrt() * poly;
    if z >= 0.0 {
        half
    } else {
        1.0 - half
    }
}

/// records 为按时间倒序（新→旧）；从旧到新累加，出金时结算一段
fn calculate_intervals(records: &[GachaRecordRow], quality_level: i64, is_up: bool) -> Vec<i64> {
    let mut intervals = Vec::new();
    let mut accumulated = 0i64;
    for record in records.iter().rev() {
        accumulated += 1;
        if record.quality_level != quality_level {
            continue;
        }
        if is_up {
            if !is_standard_five_star(&record.name) {
                intervals.push(accumulated);
                accumulated = 0;
            }
        } else {
            intervals.push(accumulated);
            accumulated = 0;
        }
    }
    intervals
}

/// 原 CalculateCount：从旧到新找目标记录，遇五星重置为 1，其余递增
fn calculate_count(records: &[GachaRecordRow], id: &str) -> i64 {
    let mut count = 1i64;
    for record in records.iter().rev() {
        if record.quality_level == 5 && record.id == id {
            return count;
        }
        if record.quality_level == 5 {
            count = 1;
        } else {
            count += 1;
        }
    }
    0
}

fn average(values: &[i64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let sum: i64 = values.iter().sum();
    Some(sum as f64 / values.len() as f64)
}

/// 欧非分析（口径与原 UpdateLuckAnalysis 一致）
fn luck_analysis(
    fail_count: i64,
    up_count: i64,
    intervals: &[i64],
    pity: i64,
    is_character_event_pool: bool,
) -> LuckAnalysis {
    if intervals.is_empty() {
        return LuckAnalysis {
            rating: "暂无五星".into(),
            luck_value: 0,
            score_text: "还没有出金记录，暂时无法评估运气".into(),
            avg_detail_text: "平均出金: —".into(),
            off_rate_text: "歪率: —".into(),
            percentile_text: String::new(),
            comment_text: "出个金再来鉴定".into(),
        };
    }
    let avg = average(intervals).unwrap();
    let index = ((50.0 + ((LUCK_AVERAGE - avg) / LUCK_INDEX_DIVISOR) * 100.0)
        .clamp(0.0, 100.0)) as i64;
    let rating = if index >= 90 {
        "大欧皇"
    } else if index >= 75 {
        "欧皇"
    } else if index >= 60 {
        "小欧"
    } else if index >= 40 {
        "常人"
    } else if index >= 25 {
        "小非"
    } else if index >= 10 {
        "非酋"
    } else {
        "大非酋"
    };
    let percentile = normal_cdf((LUCK_AVERAGE - avg) / LUCK_STD_DEV) * 100.0;
    let fifty_fifty_count = fail_count + up_count;
    let phrases = TIER_COMMENTS.get(rating).cloned().unwrap_or_default();
    let comment = if !phrases.is_empty() {
        let idx = rand::rng().random_range(0..phrases.len());
        phrases[idx].to_string()
    } else {
        String::new()
    };
    let off_rate = if !is_character_event_pool {
        "歪率: 仅角色活动唤取池适用".to_string()
    } else if fifty_fifty_count > 0 {
        format!(
            "歪率: {:.1}%（{} 歪 / {} 小保底）",
            fail_count as f64 / fifty_fifty_count as f64 * 100.0,
            fail_count,
            fifty_fifty_count
        )
    } else {
        "歪率: 暂无小保底记录".to_string()
    };
    LuckAnalysis {
        rating: rating.to_string(),
        luck_value: index,
        score_text: format!("欧非指数: {} / 100（越高越欧）", index),
        avg_detail_text: format!("平均出金: {:.1} 抽（保底 {} 抽）", avg, pity),
        off_rate_text: off_rate,
        percentile_text: format!("估算击败了 {:.0}% 的玩家（按出金抽数）", percentile),
        comment_text: comment,
    }
}

/// 单卡池统计（口径与原 calculateStatistics 一致）
pub fn calculate_statistics(uid: &str, card_pool_id: i64, input: Vec<GachaRecordRow>) -> GachaStatistics {
    let mut records = input;
    // 稳定排序：时间倒序（新→旧）
    records.sort_by(|a, b| b.time.cmp(&a.time));
    let pool = card_pools().into_iter().find(|p| p.card_pool_id == card_pool_id);
    let is_character_event_pool = pool
        .as_ref()
        .map(|p| p.card_pool_type == "角色活动唤取")
        .unwrap_or(false);

    let mut rank5: Vec<GachaRecordRow> = Vec::new();
    let mut rank4: Vec<GachaRecordRow> = Vec::new();
    for r in &records {
        if r.quality_level == 5 {
            rank5.push(r.clone());
        } else if r.quality_level == 4 {
            rank4.push(r.clone());
        }
    }

    let (mut fail_count, mut up_count, mut guaranteed_count) = (0i64, 0i64, 0i64);
    let mut is_guaranteed = false;
    if is_character_event_pool {
        let mut asc = rank5.clone();
        asc.sort_by(|a, b| a.time.cmp(&b.time));
        for record in &asc {
            if is_standard_five_star(&record.name) {
                fail_count += 1;
                is_guaranteed = true;
            } else if is_guaranteed {
                guaranteed_count += 1;
                is_guaranteed = false;
            } else {
                up_count += 1;
            }
        }
    }

    let (mut since5, mut since4) = (0i64, 0i64);
    let (mut found5, mut found4) = (false, false);
    for record in &records {
        if !found5 {
            if record.quality_level == 5 {
                found5 = true;
            } else {
                since5 += 1;
            }
        }
        if !found4 {
            if record.quality_level == 4 {
                found4 = true;
            } else {
                since4 += 1;
            }
        }
        if found5 && found4 {
            break;
        }
    }

    let five_intervals = calculate_intervals(&records, 5, false);
    let four_intervals = calculate_intervals(&records, 4, false);
    let up_intervals = calculate_intervals(&records, 5, true);

    let mut details: Vec<FiveStarDetail> = Vec::new();
    details.push(FiveStarDetail {
        name: "已垫".into(),
        count: since5,
        time: records.first().map(|r| r.time.clone()).unwrap_or_default(),
        ..Default::default()
    });
    for r in &rank5 {
        let pity = if is_character_event_pool
            && pool.as_ref().map(|p| p.is_pity_enable).unwrap_or(false)
            && is_standard_five_star(&r.name)
        {
            "歪了"
        } else {
            ""
        };
        details.push(FiveStarDetail {
            name: r.name.clone(),
            count: calculate_count(&records, &r.id),
            pity: pity.to_string(),
            time: r.time.clone(),
        });
    }

    let (mut pity5, mut pity4) = (80i64, 10i64);
    if let Some(p) = &pool {
        if let Some(v) = p.five_star_pity {
            pity5 = v;
        }
        if let Some(v) = p.four_star_pity {
            pity4 = v;
        }
    }
    let pool_type = pool
        .as_ref()
        .map(|p| p.card_pool_type.to_string())
        .unwrap_or_else(|| card_pool_id.to_string());
    let latest = rank5.first().map(|r| r.time.clone()).unwrap_or_default();
    let (rate5, rate4) = if records.is_empty() {
        (0.0, 0.0)
    } else {
        (
            rank5.len() as f64 / records.len() as f64 * 100.0,
            rank4.len() as f64 / records.len() as f64 * 100.0,
        )
    };
    GachaStatistics {
        uid: uid.to_string(),
        card_pool_id,
        card_pool_type: pool_type,
        total_count: records.len() as i64,
        five_star_count: rank5.len() as i64,
        four_star_count: rank4.len() as i64,
        three_star_count: count_quality(&records, 3),
        estimated_cost: records.len() as i64 * 160,
        fail_count,
        up_count,
        guaranteed_count,
        is_character_event_pool,
        avg_five_star: average(&five_intervals),
        avg_four_star: average(&four_intervals),
        avg_up_star: if is_character_event_pool {
            average(&up_intervals)
        } else {
            None
        },
        five_star_rate: rate5,
        four_star_rate: rate4,
        since_last_five_star: since5,
        since_last_four_star: since4,
        max_pity_five_star: pity5,
        max_pity_four_star: pity4,
        latest_five_star_time: if latest.is_empty() { None } else { Some(latest) },
        five_star_intervals: five_intervals.clone(),
        four_star_intervals: four_intervals,
        up_star_intervals: up_intervals,
        five_star_details: details,
        records,
        luck: luck_analysis(fail_count, up_count, &five_intervals, pity5, is_character_event_pool),
    }
}

fn count_quality(records: &[GachaRecordRow], q: i64) -> i64 {
    records.iter().filter(|r| r.quality_level == q).count() as i64
}

/// CSV 转义（Go escapeCsv：包含引号/逗号/换行时加引号并双写引号）
fn escape_csv(v: &str) -> String {
    if v.contains('"') || v.contains(',') || v.contains('\n') || v.contains('\r') {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v.to_string()
    }
}

fn csv_headers() -> Vec<&'static str> {
    vec!["UID", "卡池", "星级", "名称", "资源类型", "时间", "记录ID"]
}

fn csv_lines(result: &crate::services::types::PagedGachaResult) -> Vec<String> {
    let mut lines = vec![csv_headers().join(",")];
    for row in &result.items {
        lines.push(
            [
                escape_csv(&row.uid),
                escape_csv(&row.card_pool_type),
                escape_csv(&row.quality_level.to_string()),
                escape_csv(&row.name),
                escape_csv(&row.resource_type),
                escape_csv(&row.time),
                escape_csv(&row.id),
            ]
            .join(","),
        );
    }
    lines
}

/// 导出 UTF-8 BOM CSV，列顺序与原 RecordsViewModel 一致
pub fn export_csv(file_path: &str, query: &RecordQuery) -> Result<i64, String> {
    let mut query = query.clone();
    query.page = Some(1);
    query.page_size = Some(100000);
    let result = database::query_records(&query);
    let count = result.total;
    let content = format!("\u{FEFF}{}", csv_lines(&result).join("\r\n"));
    std::fs::write(file_path, content).map_err(|e| e.to_string())?;
    Ok(count)
}

/// 生成统计用的卡池名（供调试）
#[allow(dead_code)]
fn pool_name_map() -> HashMap<i64, &'static str> {
    card_pools()
        .into_iter()
        .map(|p| (p.card_pool_id, p.card_pool_type))
        .collect()
}
