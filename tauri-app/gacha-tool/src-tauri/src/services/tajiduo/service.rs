//! tajiduo/service.rs —— 对应 Go services/tajiduo_service.go。
//! 异环抽卡业务编排层：会话节流 / 登录持久化 / token 自动轮换 / 本地历史累积。
//!
//! 官方接口只有约 180 天滚动明细，因此每次拉取都把出货明细合并进本地历史，
//! 跨过滚动期后仍能保留全量出货记录。卡池累计抽数(drawCount)仍以服务端为准。

use super::adapter::{
    fetch_gacha_raw, fetch_item_names, login_with_code, refresh_credential, send_captcha,
    AuthSession, TajiduoCredential, TajiduoError,
};
use super::gacha::{normalize_gacha, NormalizedDraw, NormalizedGacha, NormalizedPool};
use super::store;
use crate::services::constants::{TAJIDUO_RENEW_AFTER_SEC, TAJIDUO_RESEND_COOLDOWN_MS, TAJIDUO_SESSION_TTL_MS};
use crate::services::yhdb::{self, YhRecordQuery};
use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;

struct LiveSession {
    auth: AuthSession,
    session_id: String,
    last_sent_at: i64,
}

static SESSIONS: Mutex<Option<Sessions>> = Mutex::new(None);

struct Sessions {
    map: HashMap<String, LiveSession>,
    last_sent_by_phone: HashMap<String, i64>,
}

impl Sessions {
    fn new() -> Self {
        Sessions {
            map: HashMap::new(),
            last_sent_by_phone: HashMap::new(),
        }
    }
}

fn with_sessions<T>(f: impl FnOnce(&mut Sessions) -> T) -> T {
    let mut guard = SESSIONS.lock().unwrap();
    if guard.is_none() {
        *guard = Some(Sessions::new());
    }
    f(guard.as_mut().unwrap())
}

fn prune_sessions(now: i64, map: &mut HashMap<String, LiveSession>) {
    map.retain(|_, s| now - s.auth.created_at <= TAJIDUO_SESSION_TTL_MS);
}

fn summary_of(s: &LiveSession) -> store::AuthSessionInfo {
    let now = chrono::Utc::now().timestamp_millis();
    let mut cooldown = (TAJIDUO_RESEND_COOLDOWN_MS - (now - s.last_sent_at)) / 1000;
    if cooldown < 0 {
        cooldown = 0;
    }
    let mut expires = (TAJIDUO_SESSION_TTL_MS - (now - s.auth.created_at)) / 1000;
    if expires < 0 {
        expires = 0;
    }
    store::AuthSessionInfo {
        session_id: s.session_id.clone(),
        phone_mask: store::mask_phone(&s.auth.phone),
        cooldown_sec: cooldown,
        expires_in: expires,
    }
}

/// 当前进行中的授权会话（页面刷新后可继续输入验证码）
pub fn yh_pending_auth() -> Option<store::AuthSessionInfo> {
    with_sessions(|sessions| {
        let now = chrono::Utc::now().timestamp_millis();
        prune_sessions(now, &mut sessions.map);
        sessions.map.values().next().map(summary_of)
    })
}

/// 发送验证码；同号 60s 内不重发，未过期会话直接复用
pub fn yh_start_auth(phone_raw: &str, force: bool) -> Result<store::AuthSessionInfo, String> {
    let phone = store::keep_digits(phone_raw);
    static PHONE_RE: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"^1[3-9]\d{9}$").unwrap());
    if !PHONE_RE.is_match(&phone) {
        return Err("手机号格式不正确".into());
    }
    let now = chrono::Utc::now().timestamp_millis();
    // 先在锁内做全部决策，锁外发网络请求
    let decision = with_sessions(|sessions| {
        let now_in = chrono::Utc::now().timestamp_millis();
        prune_sessions(now_in, &mut sessions.map);
        for s in sessions.map.values() {
            if s.auth.phone == phone && !force {
                return Decision::Reuse(summary_of(s));
            }
        }
        let last = sessions.last_sent_by_phone.get(&phone).copied().unwrap_or(0);
        let wait = TAJIDUO_RESEND_COOLDOWN_MS - (now_in - last);
        if wait > 0 && !force {
            return Decision::Err(format!(
                "发送过于频繁，请 {} 秒后再试",
                wait / 1000 + 1
            ));
        }
        // force 或换号：丢弃旧会话
        let removed: Vec<String> = sessions
            .map
            .iter()
            .filter(|(_, s)| force || s.auth.phone != phone)
            .map(|(id, _)| id.clone())
            .collect();
        for id in removed {
            sessions.map.remove(&id);
        }
        Decision::Send {
            session_id: super::crypto::random_hex(12),
            device_id: super::crypto::random_hex(16),
            created_at: now,
        }
    });
    match decision {
        Decision::Reuse(info) => Ok(info),
        Decision::Err(msg) => Err(msg),
        Decision::Send { session_id, device_id, created_at } => {
            send_captcha(&phone, &device_id).map_err(|e| e.message)?;
            let info = with_sessions(|sessions| {
                let s = LiveSession {
                    auth: AuthSession { phone: phone.clone(), device_id, created_at },
                    session_id: session_id.clone(),
                    last_sent_at: now,
                };
                let info = summary_of(&s);
                sessions.map.insert(session_id.clone(), s);
                sessions.last_sent_by_phone.insert(phone.clone(), now);
                info
            });
            Ok(info)
        }
    }
}

enum Decision {
    Reuse(store::AuthSessionInfo),
    Err(String),
    Send { session_id: String, device_id: String, created_at: i64 },
}

/// 提交验证码登录并持久化凭证
pub fn yh_complete_auth(session_id: &str, code: &str) -> Result<store::AccountSummary, String> {
    let session = with_sessions(|sessions| {
        let now = chrono::Utc::now().timestamp_millis();
        prune_sessions(now, &mut sessions.map);
        sessions.map.get(session_id).map(|s| s.auth.clone())
    });
    let Some(session) = session else {
        return Err("授权会话不存在或已过期，请重新发送验证码".into());
    };
    static CODE_RE: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"^\d{4,8}$").unwrap());
    let cleaned = code.trim();
    if !CODE_RE.is_match(cleaned) {
        return Err("验证码格式不正确".into());
    }
    let cred = login_with_code(&session, cleaned, false).map_err(|e: TajiduoError| e.message)?;
    let stored = store::save_credential(&cred, &session.phone, "")?;
    crate::log_infof!(
        "yihuan",
        "登录成功 uid={} role={} 变体={} 协议={}",
        cred.uid,
        cred.role_name,
        cred.login_variant,
        cred.protocol
    );
    with_sessions(|sessions| {
        sessions.map.remove(session_id);
    });
    Ok(stored)
}

/// 列出账号摘要
pub fn yh_list_accounts() -> Vec<store::AccountSummary> {
    store::list_stored_accounts()
}

/// 删除账号并清理该角色的历史明细
pub fn yh_remove_account(id: &str) {
    let cred = store::load_credential(id);
    store::delete_stored_account(id);
    if let Some(cred) = cred {
        if !cred.role_id.is_empty() {
            yhdb::yh_delete_draws_by_role(&cred.role_id);
        }
    }
}

/// 凭证若接近过期则轮换（轮换制，必须立即回写）
fn ensure_fresh(cred: &TajiduoCredential) -> Result<TajiduoCredential, String> {
    let age = chrono::Utc::now().timestamp_millis() - cred.obtained_at;
    if age < TAJIDUO_RENEW_AFTER_SEC * 1000 {
        return Ok(cred.clone());
    }
    crate::log_infof!("yihuan", "凭证即将过期（{}h），执行 token 轮换", age / 3600000);
    let fresh = refresh_credential(cred).map_err(|e| e.message)?;
    store::update_credential(&fresh)?;
    crate::log_infof!("yihuan", "token 轮换成功，新凭证已原子回写");
    Ok(fresh)
}

/// 按时间升序重算 cumulative（全量口径），返回倒序明细
pub fn recompute_cumulative(mut details: Vec<NormalizedDraw>) -> Vec<NormalizedDraw> {
    details.sort_by(|a, b| a.ts.cmp(&b.ts));
    let mut running = 0i64;
    for d in details.iter_mut() {
        running += d.draws;
        d.cumulative = running;
    }
    // 倒序（新→旧）
    details.sort_by(|a, b| b.ts.cmp(&a.ts));
    details
}

/// 把数据库读取的 Map<tab, draws[]> 转成按 drawKey 去重的 Map<tab, Map<key, draw>>
fn dedup_loaded(
    loaded: BTreeMap<String, Vec<NormalizedDraw>>,
) -> BTreeMap<String, std::collections::BTreeMap<String, NormalizedDraw>> {
    let mut out: BTreeMap<String, BTreeMap<String, NormalizedDraw>> = BTreeMap::new();
    for (tab, draws) in loaded {
        let mut m = BTreeMap::new();
        for d in draws {
            m.insert(yhdb::draw_key_of(&d), d);
        }
        out.insert(tab, m);
    }
    out
}

/// 合并官方新数据进数据库历史（按 roleId），返回全量结果
fn merge_history(role_id: &str, fresh: NormalizedGacha) -> NormalizedGacha {
    let loaded = yhdb::yh_load_draws(role_id);
    let mut pool_map = dedup_loaded(loaded);
    for pool in &fresh.pools {
        let m = pool_map.entry(pool.tab.clone()).or_default();
        for d in &pool.details {
            m.insert(yhdb::draw_key_of(d), d.clone());
        }
    }
    // 全量重算 cumulative 后写回数据库
    let mut final_map: BTreeMap<String, BTreeMap<String, NormalizedDraw>> = BTreeMap::new();
    for (tab, m) in pool_map {
        let mut recomputed = BTreeMap::new();
        for d in recompute_cumulative(m.into_values().collect()) {
            recomputed.insert(yhdb::draw_key_of(&d), d);
        }
        final_map.insert(tab, recomputed);
    }
    yhdb::yh_upsert_draws(role_id, &final_map);

    // 卡池累计抽数取「服务端值」与「本地明细和」的较大者：本地历史更全时用本地值
    let mut merged_pools: Vec<NormalizedPool> = Vec::with_capacity(fresh.pools.len());
    let mut extra = 0i64;
    for p in &fresh.pools {
        let empty = BTreeMap::new();
        let map = final_map.get(&p.tab).unwrap_or(&empty);
        let all = recompute_cumulative(map.values().cloned().collect());
        let draw_sum: i64 = all.iter().map(|d| d.draws).sum();
        let mut historical = all.len() as i64 - p.detail_count;
        if historical < 0 {
            historical = 0;
        }
        extra += historical;
        let mut draw_count = p.draw_count;
        if draw_sum > draw_count {
            draw_count = draw_sum;
        }
        merged_pools.push(NormalizedPool {
            tab: p.tab.clone(),
            draw_count,
            rare_count: all.len() as i64,
            average: pool_average(draw_sum, all.len() as i64),
            pity_max: p.pity_max,
            detail_count: all.len() as i64,
            draw_sum,
            draw_consistent: draw_sum == draw_count,
            coverage: 1.0,
            items: p.items.clone(),
            details: all,
            historical_only_count: historical,
        });
    }
    if extra > 0 {
        crate::log_infof!("yihuan", "本地历史合并完成：额外保留 {} 条滚动期外明细", extra);
    }
    let total_detail: i64 = merged_pools.iter().map(|p| p.detail_count).sum();
    NormalizedGacha {
        role_id: fresh.role_id,
        role_name: fresh.role_name,
        level: fresh.level,
        luck_title: fresh.luck_title,
        total_draw: fresh.total_draw,
        total_rare: fresh.total_rare,
        total_detail,
        pools: merged_pools,
        fetched_at: fresh.fetched_at,
    }
}

fn pool_average(draw_sum: i64, detail_count: i64) -> f64 {
    if detail_count == 0 {
        return 0.0;
    }
    let avg = draw_sum as f64 / detail_count as f64;
    ((avg * 10.0 + 0.5) as i64) as f64 / 10.0
}

/// 导入外部历史（seed，例如小黑盒导出的更全历史），合并进数据库的角色历史。
/// seed 文件格式：version 2 + pools[].details[]。返回本次新增条数。
pub fn import_seed(seed_path: &str, account_id: &str) -> Result<i64, String> {
    let Some(cred) = store::load_credential(account_id) else {
        return Err(no_account_err(account_id));
    };
    let target_role_id = if cred.role_id.is_empty() { cred.uid.clone() } else { cred.role_id.clone() };
    let data = std::fs::read(seed_path).map_err(|_| "无法读取导入文件".to_string())?;
    #[derive(serde::Deserialize, Default)]
    #[serde(default)]
    struct Seed {
        version: i64,
        pools: Vec<crate::services::yhdb::LegacyHistoryPool>,
    }
    let seed: Seed = serde_json::from_slice(&data)
        .map_err(|_| "无法解析导入文件（不是有效的 JSON）".to_string())?;
    if seed.version != 2 || seed.pools.is_empty() {
        return Err("导入格式不正确（需要 version 2 + pools）".into());
    }
    let loaded = yhdb::yh_load_draws(&target_role_id);
    let mut pool_map = dedup_loaded(loaded);
    let mut seed_total = 0i64;
    for hp in &seed.pools {
        let m = pool_map.entry(hp.tab.clone()).or_default();
        for d in &hp.details {
            seed_total += 1;
            let key = yhdb::draw_key_of(d);
            m.entry(key).or_insert_with(|| d.clone());
        }
    }
    let mut final_map: BTreeMap<String, BTreeMap<String, NormalizedDraw>> = BTreeMap::new();
    for (tab, m) in pool_map {
        let mut recomputed = BTreeMap::new();
        for d in recompute_cumulative(m.into_values().collect()) {
            recomputed.insert(yhdb::draw_key_of(&d), d);
        }
        final_map.insert(tab, recomputed);
    }
    let added = yhdb::yh_upsert_draws(&target_role_id, &final_map);
    crate::log_infof!(
        "yihuan",
        "seed 导入完成：目标 roleId={}，新增 {} 条，跳过 {} 条重复",
        target_role_id,
        added,
        seed_total - added
    );
    Ok(added)
}

/// 刷新单个账号：token 轮换 → 拉数 → 归一化 → 合并本地历史
pub fn yh_refresh_account(account_id: &str) -> Result<NormalizedGacha, String> {
    let Some(cred) = store::load_credential(account_id) else {
        return Err(no_account_err(account_id));
    };
    let role_id = if cred.role_id.is_empty() { cred.uid.clone() } else { cred.role_id.clone() };
    let pull = |c: &TajiduoCredential| -> Result<NormalizedGacha, TajiduoError> {
        let raw = fetch_gacha_raw(c)?;
        let names = fetch_item_names(c);
        if names.is_empty() {
            crate::log_warnf!("yihuan", "角色字典获取失败，部分名称将显示 ID");
        }
        Ok(normalize_gacha(&raw, &names, chrono::Utc::now().timestamp_millis()))
    };

    let fresh = ensure_fresh(&cred)?;
    match pull(&fresh) {
        Ok(normalized) => Ok(merge_history(&role_id, normalized)),
        Err(err) => {
            // 凭证失效：轮换一次再重试；轮换也失败则要求重新登录
            if err.kind == "auth_expired" || err.status == 402 {
                crate::log_warnf!("yihuan", "接口返回凭证失效，尝试 refreshToken 后重试");
                let refreshed = refresh_credential(&cred).map_err(|e| e.message)?;
                store::update_credential(&refreshed)?;
                let normalized = pull(&refreshed).map_err(|e| e.message)?;
                return Ok(merge_history(&role_id, normalized));
            }
            Err(err.message)
        }
    }
}

/// 只读本地数据库历史，不联网（进页面默认显示用）
pub fn yh_load_local_gacha(account_id: &str) -> Option<NormalizedGacha> {
    let cred = store::load_credential(account_id)?;
    let role_id = if cred.role_id.is_empty() { cred.uid.clone() } else { cred.role_id.clone() };
    let pool_map = yhdb::yh_load_draws(&role_id);
    let empty = pool_map.values().all(|arr| arr.is_empty());
    if empty {
        return None;
    }
    let mut pools: Vec<NormalizedPool> = Vec::new();
    for (tab, arr) in &pool_map {
        let details = recompute_cumulative(arr.clone());
        let draw_sum: i64 = details.iter().map(|d| d.draws).sum();
        let pity_max = details.first().map(|d| d.pity_max).unwrap_or(0);
        pools.push(NormalizedPool {
            tab: tab.clone(),
            draw_count: draw_sum,
            rare_count: details.len() as i64,
            average: pool_average(draw_sum, details.len() as i64),
            pity_max,
            detail_count: details.len() as i64,
            draw_sum,
            draw_consistent: true,
            coverage: 1.0,
            items: Vec::new(),
            details,
            historical_only_count: 0,
        });
    }
    let total_draw: i64 = pools.iter().map(|p| p.draw_count).sum();
    let total_rare: i64 = pools.iter().map(|p| p.rare_count).sum();
    let total_detail: i64 = pools.iter().map(|p| p.detail_count).sum();
    Some(NormalizedGacha {
        role_id,
        role_name: cred.role_name,
        level: 0,
        luck_title: String::new(),
        total_draw,
        total_rare,
        total_detail,
        pools,
        fetched_at: chrono::Utc::now().timestamp_millis(),
    })
}

/// 异环记录 CSV 导出（UTF-8 BOM，列序与 Electron 版一致）
pub fn yh_export_csv(query: &YhRecordQuery, file_path: &str) -> Result<i64, String> {
    let mut query = query.clone();
    query.page = Some(1);
    query.page_size = Some(100000);
    let result = yhdb::yh_query_records(&query);
    let count = result.total;
    let mut lines = vec!["角色ID,卡池,物品ID,名称,本次抽数,累计抽数,出货时间".to_string()];
    for r in &result.items {
        lines.push(
            [
                csv_escape(&r.role_id),
                csv_escape(&r.tab),
                csv_escape(&r.item_id),
                csv_escape(&r.name),
                csv_escape(&r.draws.to_string()),
                csv_escape(&r.cumulative.to_string()),
                csv_escape(&r.time),
            ]
            .join(","),
        );
    }
    let content = format!("\u{FEFF}{}", lines.join("\r\n"));
    std::fs::write(file_path, content).map_err(|e| e.to_string())?;
    Ok(count)
}

fn csv_escape(v: &str) -> String {
    if v.contains('"') || v.contains(',') || v.contains('\n') || v.contains('\r') {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v.to_string()
    }
}

/// 账号行存在但凭证读不出来（如由旧版应用加密）时给出更准确的提示
pub fn no_account_err(account_id: &str) -> String {
    if super::store::yh_get_account(account_id).is_some() {
        return "凭证无法解密（可能由旧版应用加密），请重新登录".into();
    }
    "账号不存在，请重新登录".into()
}

/// 供 ipc 层调用：PendingAuth 直接序列化（None → null）
pub fn pending_auth_json() -> serde_json::Value {
    match yh_pending_auth() {
        Some(info) => serde_json::to_value(info).unwrap_or(serde_json::Value::Null),
        None => serde_json::Value::Null,
    }
}
