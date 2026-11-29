//! services/yhdb.rs —— 对应 Go services/yhdb.go。
//! 异环数据的 SQLite 存储层（与鸣潮共用 wave_gacha.db，独立表）。
//! 账号凭证 CRUD 在 tajiduo/store.rs（YhAccounts 表）。

use crate::services::database;
use crate::services::paths::tajiduo_dir;
use crate::services::tajiduo::gacha::NormalizedDraw;
use std::collections::BTreeMap;


// ---------- 抽卡历史明细 ----------

/// DrawKey = itemId|秒级ts|draws，保证去重
pub fn draw_key_of(d: &NormalizedDraw) -> String {
    format!("{}|{}|{}", d.item_id, d.ts / 1000, d.draws)
}

const YH_DRAW_COLS: &str = "\"Tab\",\"ItemId\",\"Name\",\"NameSource\",\"Draws\",\"Cumulative\",\"Ts\",\"Time\",\"LuckyType\",\"PityMax\",\"PityPct\",\"NearPity\"";

/// 读取某角色全部历史明细（按 tab 分组、时间倒序）
pub fn yh_load_draws(role_id: &str) -> BTreeMap<String, Vec<NormalizedDraw>> {
    database::with_core_db(|conn| {
        let sql = format!(
            "SELECT {YH_DRAW_COLS} FROM \"YhGachaRecords\" WHERE \"RoleId\"=?1"
        );
        let Ok(mut stmt) = conn.prepare(&sql) else {
            return BTreeMap::new();
        };
        let Ok(rows) = stmt.query_map([role_id], |row| {
            let tab: String = row.get(0)?;
            let item_id: String = row.get(1)?;
            let name: String = row.get(2)?;
            let name_source: String = row.get(3)?;
            let draws: i64 = row.get(4)?;
            let cumulative: i64 = row.get(5)?;
            let ts: i64 = row.get(6)?;
            let time: String = row.get(7)?;
            let lucky_type: Option<i64> = row.get(8)?;
            let pity_max: i64 = row.get(9)?;
            let pity_pct: Option<String> = row.get(10)?;
            let near_pity: i64 = row.get(11)?;
            let mut d = NormalizedDraw {
                item_id,
                name,
                name_source,
                draws,
                cumulative,
                ts,
                time,
                lucky_type: lucky_type
                    .map(|v| serde_json::Value::from(v as f64))
                    .unwrap_or(serde_json::Value::Null),
                pity_max,
                pity_pct: None,
                near_pity: near_pity == 1,
            };
            if let Some(s) = pity_pct {
                if !s.is_empty() {
                    if let Ok(v) = s.parse::<f64>() {
                        d.pity_pct = Some(v);
                    }
                }
            }
            Ok((tab, d))
        }) else {
            return BTreeMap::new();
        };
        let mut out: BTreeMap<String, Vec<NormalizedDraw>> = BTreeMap::new();
        for row in rows.flatten() {
            out.entry(row.0).or_default().push(row.1);
        }
        for arr in out.values_mut() {
            arr.sort_by(|a, b| b.ts.cmp(&a.ts));
        }
        out
    })
}

fn to_yh_row(role_id: &str, tab: &str, d: &NormalizedDraw, updated_at: i64) -> Vec<rusqlite::types::Value> {
    let lucky_type = match &d.lucky_type {
        serde_json::Value::Number(n) => n.as_f64().map(|f| rusqlite::types::Value::Integer(f as i64)),
        _ => None,
    };
    let pity_pct = d
        .pity_pct
        .map(|v| rusqlite::types::Value::Text(format_float_go(v)));
    let near_pity = if d.near_pity { 1 } else { 0 };
    vec![
        rusqlite::types::Value::Text(draw_key_of(d)),
        rusqlite::types::Value::Text(role_id.to_string()),
        rusqlite::types::Value::Text(tab.to_string()),
        rusqlite::types::Value::Text(d.item_id.clone()),
        rusqlite::types::Value::Text(d.name.clone()),
        rusqlite::types::Value::Text(d.name_source.clone()),
        rusqlite::types::Value::Integer(d.draws),
        rusqlite::types::Value::Integer(d.cumulative),
        rusqlite::types::Value::Integer(d.ts),
        rusqlite::types::Value::Text(d.time.clone()),
        lucky_type.unwrap_or(rusqlite::types::Value::Null),
        rusqlite::types::Value::Integer(d.pity_max),
        pity_pct.unwrap_or(rusqlite::types::Value::Null),
        rusqlite::types::Value::Integer(near_pity),
        rusqlite::types::Value::Integer(updated_at),
    ]
}

/// Go strconv.FormatFloat(v, 'f', -1, 64)：最短十进制表示（无科学计数法）
fn format_float_go(v: f64) -> String {
    let s = format!("{v}");
    if s.contains('e') || s.contains('E') {
        // 极端值退回定点表示
        format!("{v:.6}").trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}

/// 批量写入/更新明细（按 drawKey upsert）。返回实际新增条数。
pub fn yh_upsert_draws(role_id: &str, pool_map: &BTreeMap<String, BTreeMap<String, NormalizedDraw>>) -> i64 {
    let now = chrono::Utc::now().timestamp_millis();
    let mut all_rows: Vec<Vec<rusqlite::types::Value>> = Vec::new();
    for (tab, m) in pool_map {
        for d in m.values() {
            all_rows.push(to_yh_row(role_id, tab, d, now));
        }
    }
    database::with_core_db(|conn| {
        // 先统计已有 key，得出新增数
        let mut added = 0i64;
        let mut existing: std::collections::HashSet<String> = std::collections::HashSet::new();
        if let Ok(mut stmt) = conn.prepare("SELECT \"DrawKey\" FROM \"YhGachaRecords\" WHERE \"RoleId\"=?1") {
            if let Ok(rows) = stmt.query_map([role_id], |r| r.get::<_, String>(0)) {
                for k in rows.flatten() {
                    existing.insert(k);
                }
            }
        }
        for row in &all_rows {
            if let rusqlite::types::Value::Text(k) = &row[0] {
                if !existing.contains(k) {
                    added += 1;
                }
            }
        }
        for row in &all_rows {
            let res = conn.execute(
                "INSERT INTO \"YhGachaRecords\" (\"DrawKey\",\"RoleId\",\"Tab\",\"ItemId\",\"Name\",\"NameSource\",\"Draws\",\"Cumulative\",\"Ts\",\"Time\",\"LuckyType\",\"PityMax\",\"PityPct\",\"NearPity\",\"UpdatedAt\")
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15)
                 ON CONFLICT(\"DrawKey\") DO UPDATE SET
                 \"RoleId\"=excluded.\"RoleId\",\"Tab\"=excluded.\"Tab\",\"ItemId\"=excluded.\"ItemId\",\"Name\"=excluded.\"Name\",
                 \"NameSource\"=excluded.\"NameSource\",\"Draws\"=excluded.\"Draws\",\"Cumulative\"=excluded.\"Cumulative\",
                 \"Ts\"=excluded.\"Ts\",\"Time\"=excluded.\"Time\",\"LuckyType\"=excluded.\"LuckyType\",\"PityMax\"=excluded.\"PityMax\",
                 \"PityPct\"=excluded.\"PityPct\",\"NearPity\"=excluded.\"NearPity\",\"UpdatedAt\"=excluded.\"UpdatedAt\"",
                rusqlite::params_from_iter(row.iter()),
            );
            if let Err(e) = res {
                crate::log_errorf!("yihuan", "upsert 异环明细失败: {e}");
            }
        }
        added
    })
}

/// 删除某角色全部历史（账号删除时调用）
pub fn yh_delete_draws_by_role(role_id: &str) {
    database::with_core_db(|conn| {
        let _ = conn.execute("DELETE FROM \"YhGachaRecords\" WHERE \"RoleId\"=?1", [role_id]);
    });
}

// ---------- 记录管理（查询 / 改名 / 删除 / 统计）----------

/// 异环抽卡明细行（对应 YhGachaRecords 表）
#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct YhRecordRow {
    #[serde(rename = "drawKey")]
    pub draw_key: String,
    #[serde(rename = "roleId")]
    pub role_id: String,
    pub tab: String,
    #[serde(rename = "itemId")]
    pub item_id: String,
    pub name: String,
    #[serde(rename = "nameSource")]
    pub name_source: String,
    pub draws: i64,
    pub cumulative: i64,
    pub ts: i64,
    pub time: String,
    pub lucky_type: Option<i64>,
    #[serde(rename = "pityMax")]
    pub pity_max: i64,
    #[serde(rename = "pityPct")]
    pub pity_pct: Option<f64>,
    #[serde(rename = "nearPity")]
    pub near_pity: bool,
    #[serde(rename = "updatedAt")]
    pub updated_at: i64,
}

/// 异环记录管理筛选条件
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct YhRecordQuery {
    pub role_id: Option<String>,
    pub tab: Option<String>,
    pub keyword: Option<String>,
    pub sort_by: String,
    pub sort_order: String,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct YhSummary {
    pub total: i64,
    #[serde(rename = "totalDraws")]
    pub total_draws: i64,
    pub pools: i64,
    #[serde(rename = "latestTime")]
    pub latest_time: Option<String>,
}

#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct YhPagedResult {
    pub items: Vec<YhRecordRow>,
    pub total: i64,
    pub page: i64,
    #[serde(rename = "pageSize")]
    pub page_size: i64,
    pub summary: YhSummary,
}

const YH_RECORD_COLS: &str = "\"DrawKey\",\"RoleId\",\"Tab\",\"ItemId\",\"Name\",\"NameSource\",\"Draws\",\"Cumulative\",\"Ts\",\"Time\",\"LuckyType\",\"PityMax\",\"PityPct\",\"NearPity\",\"UpdatedAt\"";

fn scan_yh_record(row: &rusqlite::Row) -> rusqlite::Result<YhRecordRow> {
    let lucky_type: Option<i64> = row.get(10)?;
    let pity_pct: Option<String> = row.get(12)?;
    let near_pity: i64 = row.get(13)?;
    Ok(YhRecordRow {
        draw_key: row.get(0)?,
        role_id: row.get(1)?,
        tab: row.get(2)?,
        item_id: row.get(3)?,
        name: row.get(4)?,
        name_source: row.get(5)?,
        draws: row.get(6)?,
        cumulative: row.get(7)?,
        ts: row.get(8)?,
        time: row.get(9)?,
        lucky_type,
        pity_max: row.get(11)?,
        pity_pct: pity_pct.and_then(|s| if s.is_empty() { None } else { s.parse::<f64>().ok() }),
        near_pity: near_pity == 1,
        updated_at: row.get(14)?,
    })
}

fn select_yh_records(where_clause: &str, params: &[&dyn rusqlite::ToSql]) -> Vec<YhRecordRow> {
    database::with_core_db(|conn| {
        let sql = if where_clause.is_empty() {
            format!("SELECT {YH_RECORD_COLS} FROM \"YhGachaRecords\"")
        } else {
            format!("SELECT {YH_RECORD_COLS} FROM \"YhGachaRecords\" WHERE {where_clause}")
        };
        let Ok(mut stmt) = conn.prepare(&sql) else {
            return Vec::new();
        };
        let collected = match stmt.query_map(rusqlite::params_from_iter(params.iter()), scan_yh_record) {
            Ok(rows) => rows.flatten().collect(),
            Err(_) => Vec::new(),
        };
        collected
    })
}

/// 分页查询异环抽卡明细（记录管理页用）
pub fn yh_query_records(q: &YhRecordQuery) -> YhPagedResult {
    let mut conds: Vec<String> = Vec::new();
    let mut args: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();
    if let Some(r) = &q.role_id {
        if !r.is_empty() {
            conds.push("\"RoleId\"=?".into());
            args.push(Box::new(r.clone()));
        }
    }
    if let Some(t) = &q.tab {
        if !t.is_empty() {
            conds.push("\"Tab\"=?".into());
            args.push(Box::new(t.clone()));
        }
    }
    if let Some(kw) = &q.keyword {
        if !kw.is_empty() {
            conds.push("\"Name\" LIKE ?".into());
            args.push(Box::new(format!("%{kw}%")));
        }
    }
    let cond_sql = conds.join(" AND ");
    let param_refs: Vec<&dyn rusqlite::ToSql> = args.iter().map(|b| b.as_ref()).collect();
    let mut all = select_yh_records(&cond_sql, &param_refs);
    let sort_by = match q.sort_by.as_str() {
        "draws" => 1,
        "cumulative" => 2,
        "name" => 3,
        _ => 0, // time/ts
    };
    let desc = q.sort_order != "asc";
    match sort_by {
        1 => all.sort_by_key(|r| r.draws),
        2 => all.sort_by_key(|r| r.cumulative),
        3 => all.sort_by(|a, b| a.name.cmp(&b.name)),
        _ => all.sort_by_key(|r| r.ts),
    }
    if desc {
        all.reverse();
    }
    let page = crate::services::constants::clamp_i64(q.page.unwrap_or(1), 1, 1 << 30);
    let page_size = crate::services::constants::clamp_i64(q.page_size.unwrap_or(50), 1, 500);
    let start = ((page - 1) * page_size) as usize;
    let mut total_draws = 0i64;
    let mut pools: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut max_ts = 0i64;
    for r in &all {
        total_draws += r.draws;
        pools.insert(r.tab.clone());
        if r.ts > max_ts {
            max_ts = r.ts;
        }
    }
    let items: Vec<YhRecordRow> = if start < all.len() {
        let end = (start + page_size as usize).min(all.len());
        all[start..end].to_vec()
    } else {
        Vec::new()
    };
    let latest = if max_ts > 0 {
        chrono::DateTime::from_timestamp_millis(max_ts)
            .map(|d| d.with_timezone(&chrono::Utc).format("%Y-%m-%dT%H:%M").to_string())
    } else {
        None
    };
    YhPagedResult {
        items,
        total: all.len() as i64,
        page,
        page_size,
        summary: YhSummary {
            total: all.len() as i64,
            total_draws,
            pools: pools.len() as i64,
            latest_time: latest,
        },
    }
}

/// 编辑明细（目前只允许改名/抽数/时间，drawKey 为主键不可改）
pub fn yh_update_record(draw_key: &str, patch: &serde_json::Value) {
    let name = nullable_string(patch.get("name"));
    let draws = nullable_int(patch.get("draws"));
    let time = nullable_string(patch.get("time"));
    let now = chrono::Utc::now().timestamp_millis();
    database::with_core_db(|conn| {
        let _ = conn.execute(
            "UPDATE \"YhGachaRecords\" SET
             \"Name\"=COALESCE(?1, \"Name\"), \"Draws\"=COALESCE(?2, \"Draws\"), \"Time\"=COALESCE(?3, \"Time\"), \"UpdatedAt\"=?4
             WHERE \"DrawKey\"=?5",
            rusqlite::params![name, draws, time, now, draw_key],
        );
    });
}

/// 删除单条明细
pub fn yh_delete_record(draw_key: &str) {
    database::with_core_db(|conn| {
        let _ = conn.execute("DELETE FROM \"YhGachaRecords\" WHERE \"DrawKey\"=?1", [draw_key]);
    });
}

fn nullable_string(v: Option<&serde_json::Value>) -> Option<String> {
    v.and_then(|x| x.as_str()).filter(|s| !s.is_empty()).map(|s| s.to_string())
}

fn nullable_int(v: Option<&serde_json::Value>) -> Option<i64> {
    v.and_then(|x| x.as_f64()).map(|f| f as i64)
}

// ---------- 旧 JSON → SQLite 一次性迁移 ----------

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LegacyHistoryPool {
    pub tab: String,
    pub details: Vec<NormalizedDraw>,
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct LegacyHistoryFile {
    version: i64,
    #[serde(rename = "roleId")]
    role_id: String,
    #[serde(rename = "accountId")]
    account_id: String,
    pools: Vec<LegacyHistoryPool>,
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default)]
struct LegacyAccountFile {
    version: i64,
    accounts: Vec<crate::services::tajiduo::store::YhAccountRow>,
}

/**
 * 幂等迁移旧 JSON 数据进 SQLite：
 * - accounts.json → YhAccounts
 * - history_<roleId|accountId>.json → YhGachaRecords
 * 迁移完成后把 JSON 重命名为 .imported。
 */
pub fn migrate_legacy_json_to_db() {
    let dir = tajiduo_dir();
    // 1) 账号
    let acc_file = dir.join("accounts.json");
    if acc_file.exists() {
        if let Ok(data) = std::fs::read(&acc_file) {
            if let Ok(parsed) = serde_json::from_slice::<LegacyAccountFile>(&data) {
                let total = parsed.accounts.len();
                let mut added = 0i64;
                for a in &parsed.accounts {
                    if yh_get_account(&a.id).is_none() {
                        crate::services::tajiduo::store::yh_upsert_account(a);
                        added += 1;
                    }
                }
                if added > 0 {
                    crate::log_infof!("yihuan", "JSON→SQLite 迁移：账号 {} 条", added);
                }
                if added == 0 || added as usize == total {
                    let _ = std::fs::rename(&acc_file, acc_file.with_extension("json.imported"));
                }
            }
        }
    }
    // 2) 历史明细
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for e in entries.flatten() {
            let f = e.file_name().to_string_lossy().into_owned();
            if !f.ends_with(".json") || f.ends_with(".imported") || !f.starts_with("history_") {
                continue;
            }
            let path = dir.join(&f);
            let Ok(data) = std::fs::read(&path) else { continue };
            let Ok(parsed) = serde_json::from_slice::<LegacyHistoryFile>(&data) else { continue };
            let raw_id = if parsed.role_id.is_empty() { parsed.account_id.clone() } else { parsed.role_id.clone() };
            if raw_id.is_empty() || parsed.pools.is_empty() {
                continue;
            }
            // 旧 accountId（uid_deviceId）不是真实游戏 UID：映射到该账号的 roleId
            let mut role_id = raw_id.clone();
            let mut account: Option<super::tajiduo::store::YhAccountRow> = None;
            for a in crate::services::tajiduo::store::yh_get_all_accounts() {
                if a.id == raw_id || a.uid == raw_id {
                    account = Some(a);
                    break;
                }
            }
            if let Some(a) = &account {
                role_id = a.role_id.clone();
            }
            let mut pool_map: BTreeMap<String, BTreeMap<String, NormalizedDraw>> = BTreeMap::new();
            for hp in &parsed.pools {
                let m = pool_map.entry(hp.tab.clone()).or_default();
                for d in &hp.details {
                    m.insert(draw_key_of(d), d.clone());
                }
            }
            let added = yh_upsert_draws(&role_id, &pool_map);
            if added > 0 {
                crate::log_infof!("yihuan", "JSON→SQLite 迁移：{} → roleId={}，新增 {} 条", f, role_id, added);
            }
            if account.is_some() {
                let _ = std::fs::rename(&path, path.with_extension("json.imported"));
            }
        }
    }
    // 3) 清理历史遗留的孤儿明细
    cleanup_orphan_draws();
}

/// 删除 roleId 无法对应任何真实游戏角色的明细（旧迁移 bug 遗留）
fn cleanup_orphan_draws() {
    let roles: std::collections::HashSet<String> = crate::services::tajiduo::store::yh_get_all_accounts()
        .into_iter()
        .map(|a| a.role_id)
        .collect();
    let orphan_role_ids: Vec<String> = database::with_core_db(|conn| {
        let Ok(mut stmt) = conn.prepare("SELECT DISTINCT \"RoleId\" FROM \"YhGachaRecords\"") else {
            return Vec::new();
        };
        let Ok(rows) = stmt.query_map([], |r| r.get::<_, String>(0)) else {
            return Vec::new();
        };
        rows.flatten().filter(|rid| !roles.contains(rid)).collect()
    });
    for rid in orphan_role_ids {
        let n = delete_draws_count(&rid);
        crate::log_infof!("yihuan", "清理孤儿明细：roleId={} {} 条（旧迁移 bug 遗留）", rid, n);
    }
}

fn delete_draws_count(role_id: &str) -> i64 {
    database::with_core_db(|conn| {
        conn.execute("DELETE FROM \"YhGachaRecords\" WHERE \"RoleId\"=?1", [role_id])
            .unwrap_or(0) as i64
    })
}

// 供迁移模块使用的账号查询转发（与 store 共享核心库连接）
pub fn yh_get_account(id: &str) -> Option<crate::services::tajiduo::store::YhAccountRow> {
    crate::services::tajiduo::store::yh_get_account(id)
}
