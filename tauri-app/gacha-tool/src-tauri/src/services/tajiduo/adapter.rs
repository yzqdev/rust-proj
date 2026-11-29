//! tajiduo/adapter.rs —— 对应 Go services/tajiduo_adapter.go。
//! 塔吉多（异环 gameId=1289）协议适配器。
//! Rust 移植自 Go 版（其移植自 lvdashuaibi11/nte-assistant/core/adapter.py）。
//! 这是逆向的 App 私有接口，非公开 API；官方改版时需更新常量。

use super::crypto;
use crate::services::constants::*;
use std::collections::HashMap;

/** 协议错误分级：鉴权失效 / 刷新失效 / 协议改版 / 普通 API 错误 / 网络错误 */
#[derive(Debug, Clone)]
pub struct TajiduoError {
    pub kind: &'static str,
    pub message: String,
    pub status: i64,
    /// Go 版保留字段（当前协议未携带细分 code）
    #[allow(dead_code)]
    pub code: serde_json::Value,
}

impl std::fmt::Display for TajiduoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

pub fn tajiduo_err(kind: &'static str, message: &str, status: i64) -> TajiduoError {
    TajiduoError {
        kind,
        message: message.to_string(),
        status,
        code: serde_json::Value::Null,
    }
}

pub struct HttpResult {
    pub status: i64,
    pub payload: Option<serde_json::Value>,
}

/// HTTP + JSON 请求；form 时用 x-www-form-urlencoded；错误响应也返回给 classify 处理
pub fn request_json(
    method: &str,
    url: &str,
    params: &HashMap<String, String>,
    form: &HashMap<String, String>,
    headers: &HashMap<String, String>,
) -> Result<HttpResult, TajiduoError> {
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()
        .map_err(|e| tajiduo_err("network_error", &e.to_string(), -1))?;

    let mut full_url = url.to_string();
    if !params.is_empty() {
        let mut pairs: Vec<String> = params
            .iter()
            .map(|(k, v)| format!("{}={}", urlencode(k), urlencode(v)))
            .collect();
        pairs.sort();
        full_url = format!("{full_url}?{}", pairs.join("&"));
    }
    let mut req = match method {
        "GET" => client.get(&full_url),
        _ => client.post(&full_url),
    };
    req = req
        .header("User-Agent", TAJIDUO_USER_AGENT)
        .header("platform", "android")
        .header("Accept", "application/json, text/plain, */*");
    for (k, v) in headers {
        req = req.header(k.as_str(), v.as_str());
    }
    if !form.is_empty() {
        let mut pairs: Vec<String> = form
            .iter()
            .map(|(k, v)| format!("{}={}", urlencode(k), urlencode(v)))
            .collect();
        pairs.sort();
        req = req
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(pairs.join("&"));
    }
    let resp = req.send().map_err(|e| tajiduo_err("network_error", &e.to_string(), -1))?;
    let status = resp.status().as_u16() as i64;
    let data = resp.bytes().unwrap_or_default();
    let payload: Option<serde_json::Value> =
        serde_json::from_slice(data.trim_ascii()).unwrap_or(None);
    Ok(HttpResult { status, payload })
}

fn urlencode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(*b as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

static PROTOCOL_CHANGED_RE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"(?i)签名|sign|token|登录|参数错误|protocol|invalid").unwrap()
});

/// 错误分级：鉴权失效 / 协议改版 / 普通业务错误；ok 时返回 None
pub fn classify(res: &HttpResult) -> Option<TajiduoError> {
    let status = res.status;
    let payload = res.payload.as_ref();
    if status < 0 {
        return Some(tajiduo_err("network_error", "网络请求失败", status));
    }
    if status == 401 || status == 402 {
        return Some(tajiduo_err("auth_expired", &format!("凭证已失效（HTTP {status}）"), status));
    }
    if status >= 400 {
        return Some(tajiduo_err("api_error", &format!("HTTP {status}"), status));
    }
    let Some(p) = payload else {
        return Some(tajiduo_err("api_error", "响应不是 JSON", status));
    };
    let mut msg = payload_string(p, "msg");
    if msg.is_empty() {
        msg = payload_string(p, "message");
    }
    if PROTOCOL_CHANGED_RE.is_match(&msg) {
        return Some(tajiduo_err(
            "protocol_changed",
            &format!("疑似协议改版：{}", truncate(&msg, 80)),
            status,
        ));
    }
    if p.get("ok").and_then(|v| v.as_bool()).unwrap_or(false) {
        return None;
    }
    if p.get("code").and_then(|v| v.as_f64()).unwrap_or(-1.0) == 0.0 {
        return None;
    }
    Some(tajiduo_err("api_error", &truncate(&msg, 120), status))
}

pub fn payload_string(p: &serde_json::Value, key: &str) -> String {
    p.get(key).and_then(|v| v.as_str()).unwrap_or("").to_string()
}

pub fn truncate(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

pub fn tajiduo_bbs_url(key: &str) -> String {
    format!("{}{}", TAJIDUO_BBS, tajiduo_endpoint(key))
}
pub fn tajiduo_laohu_url(key: &str) -> String {
    format!("{}{}", TAJIDUO_LAOHU, tajiduo_endpoint(key))
}

fn common_sms(phone: &str, device_id: &str) -> HashMap<String, String> {
    HashMap::from([
        ("deviceType".to_string(), TAJIDUO_DEVICE_MODEL.to_string()),
        ("deviceId".to_string(), device_id.to_string()),
        ("deviceName".to_string(), TAJIDUO_DEVICE_MODEL.to_string()),
        ("versionCode".to_string(), "1".to_string()),
        ("appId".to_string(), TAJIDUO_APP_ID_LAOHU.to_string()),
        ("deviceSys".to_string(), TAJIDUO_DEVICE_SYS.to_string()),
        ("cellphone".to_string(), phone.to_string()),
        ("deviceModel".to_string(), TAJIDUO_DEVICE_MODEL.to_string()),
        ("sdkVersion".to_string(), TAJIDUO_SDK_VERSION.to_string()),
        ("bid".to_string(), TAJIDUO_BID.to_string()),
        ("channelId".to_string(), TAJIDUO_CHANNEL_ID.to_string()),
    ])
}

pub fn auth_headers(access_token: &str, uid: &str, device_id: &str) -> HashMap<String, String> {
    HashMap::from([
        ("authorization".to_string(), access_token.to_string()),
        ("uid".to_string(), uid.to_string()),
        ("deviceid".to_string(), device_id.to_string()),
        ("appversion".to_string(), TAJIDUO_APP_VERSION.to_string()),
        ("debug-uid".to_string(), "3".to_string()),
        (
            "ds".to_string(),
            crypto::make_ds(TAJIDUO_APP_VERSION, TAJIDUO_DS_SECRET),
        ),
    ])
}

/// 登录凭证
#[derive(Debug, Clone, Default)]
pub struct TajiduoCredential {
    pub uid: String,
    pub access_token: String,
    pub refresh_token: String,
    pub device_id: String,
    pub role_id: String,
    pub role_name: String,
    /// v1 / v2
    pub protocol: String,
    pub obtained_at: i64,
    pub login_variant: String,
}

#[derive(Debug, Clone, Default)]
pub struct AuthSession {
    pub phone: String,
    pub device_id: String,
    pub created_at: i64,
}

/// 发送短信验证码（手机号仅内存流转，不落盘、不进日志）
pub fn send_captcha(phone: &str, device_id: &str) -> Result<(), TajiduoError> {
    let mut p = common_sms(phone, device_id);
    p.insert("type".to_string(), "16".to_string());
    p.insert("t".to_string(), chrono::Utc::now().timestamp().to_string());
    p.insert("areaCodeId".to_string(), TAJIDUO_AREA_CODE_ID.to_string());
    let sign = crypto::sign_params_pairs(p.iter(), TAJIDUO_SECRET);
    p.insert("sign".to_string(), sign);
    let res = request_json("POST", &tajiduo_laohu_url("sendCaptcha"), &HashMap::new(), &p, &HashMap::new())?;
    if let Some(e) = classify(&res) {
        return Err(e);
    }
    let code = res
        .payload
        .as_ref()
        .and_then(|p| p.get("code").and_then(|c| c.as_f64()))
        .unwrap_or(-1.0);
    if code != 0.0 {
        return Err(tajiduo_err("api_error", "发送验证码未成功", res.status));
    }
    Ok(())
}

/// 校验短信验证码
pub fn check_captcha(phone: &str, code: &str, device_id: &str) -> bool {
    let mut p = common_sms(phone, device_id);
    p.insert("t".to_string(), chrono::Utc::now().timestamp().to_string());
    p.insert("captcha".to_string(), code.to_string());
    let sign = crypto::sign_params_pairs(p.iter(), TAJIDUO_SECRET);
    p.insert("sign".to_string(), sign);
    match request_json("POST", &tajiduo_laohu_url("checkCaptcha"), &HashMap::new(), &p, &HashMap::new()) {
        Ok(res) => classify(&res).is_none() && code_is_zero(&res.payload),
        Err(_) => false,
    }
}

fn code_is_zero(p: &Option<serde_json::Value>) -> bool {
    p.as_ref()
        .and_then(|v| v.get("code").and_then(|c| c.as_f64()))
        .map(|c| c == 0.0)
        .unwrap_or(false)
}

struct LoginVariantOpts {
    plaintext_phone: bool,
    cloud: bool,
    with_type: bool,
}

fn login_params(phone: &str, code: &str, device_id: &str, variant: LoginVariantOpts) -> HashMap<String, String> {
    let sec = if variant.cloud { TAJIDUO_CLOUD_SECRET } else { TAJIDUO_SECRET };
    let cell = if variant.plaintext_phone {
        phone.to_string()
    } else {
        crypto::aes_ecb_b64(phone, sec).unwrap_or_default()
    };
    let captcha = crypto::aes_ecb_b64(code, sec).unwrap_or_default();
    let mut p = HashMap::from([
        ("deviceType".to_string(), TAJIDUO_DEVICE_MODEL.to_string()),
        ("idfa".to_string(), String::new()),
        ("sign".to_string(), String::new()),
        ("adm".to_string(), String::new()),
        ("deviceId".to_string(), device_id.to_string()),
        ("version".to_string(), "1".to_string()),
        ("deviceName".to_string(), TAJIDUO_DEVICE_MODEL.to_string()),
        ("mac".to_string(), String::new()),
        (
            "t".to_string(),
            chrono::Utc::now().timestamp_millis().to_string(),
        ),
        ("areaCodeId".to_string(), TAJIDUO_AREA_CODE_ID.to_string()),
        ("captcha".to_string(), captcha),
        ("appId".to_string(), TAJIDUO_APP_ID_LAOHU.to_string()),
        ("deviceSys".to_string(), TAJIDUO_DEVICE_SYS.to_string()),
        ("cellphone".to_string(), cell),
        ("deviceModel".to_string(), TAJIDUO_DEVICE_MODEL.to_string()),
        ("sdkVersion".to_string(), TAJIDUO_SDK_VERSION.to_string()),
        ("bid".to_string(), TAJIDUO_BID.to_string()),
        ("channelId".to_string(), TAJIDUO_CHANNEL_ID.to_string()),
    ]);
    if variant.with_type {
        p.insert("type".to_string(), "16".to_string());
    }
    let sign = crypto::sign_params_pairs(p.iter(), sec);
    p.insert("sign".to_string(), sign);
    p
}

/// 老虎短信登录：四组变体依次尝试，返回 (tigerToken, tigerUserId, 命中变体)
pub fn sms_login(
    phone: &str,
    code: &str,
    device_id: &str,
    skip_check: bool,
) -> Result<(String, String, String), TajiduoError> {
    if !skip_check && !check_captcha(phone, code, device_id) {
        return Err(tajiduo_err("api_error", "验证码校验失败", 0));
    }
    let variants: Vec<(&str, HashMap<String, String>)> = vec![
        ("V1-复刻开源", login_params(phone, code, device_id, LoginVariantOpts { plaintext_phone: false, cloud: false, with_type: true })),
        ("V2-明文手机号", login_params(phone, code, device_id, LoginVariantOpts { plaintext_phone: true, cloud: false, with_type: true })),
        ("V3-云SDK密钥", login_params(phone, code, device_id, LoginVariantOpts { plaintext_phone: false, cloud: true, with_type: true })),
        ("V4-无type", login_params(phone, code, device_id, LoginVariantOpts { plaintext_phone: false, cloud: false, with_type: false })),
    ];
    let mut last = "无可用响应".to_string();
    for (name, form) in variants {
        let res = request_json("POST", &tajiduo_laohu_url("smsLogin"), &HashMap::new(), &form, &HashMap::new())?;
        let (mut token, mut user_id) = (String::new(), String::new());
        if let Some(payload) = &res.payload {
            if let Some(result) = payload.get("result") {
                token = payload_string(result, "token");
                user_id = payload_string(result, "userId");
                if token.is_empty() {
                    if let Some(v) = result.get("token").and_then(|t| t.as_f64()) {
                        token = format_token_num(v);
                    }
                }
                if user_id.is_empty() {
                    if let Some(v) = result.get("userId").and_then(|t| t.as_f64()) {
                        user_id = format_token_num(v);
                    }
                }
            }
        }
        if !token.is_empty() && !user_id.is_empty() {
            return Ok((token, user_id, name.to_string()));
        }
        if let Some(payload) = &res.payload {
            let m = payload_string(payload, "msg");
            if !m.is_empty() {
                last = m;
            }
        }
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
    Err(tajiduo_err(
        "api_error",
        &format!("短信登录四组变体均未成功：{}", truncate(&last, 100)),
        0,
    ))
}

/// Go fmt.Sprintf("%v", float64)：整数形式无小数点
fn format_token_num(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

/// 用户中心登录：虎 token → accessToken（优先 V1，拿 refreshToken）
pub fn uc_login(
    tiger_token: &str,
    tiger_user_id: &str,
    device_id: &str,
    protocol: &str,
) -> Result<TajiduoCredential, TajiduoError> {
    let (ver, key) = if protocol == "v1" {
        (TAJIDUO_LEGACY_VERSION, "ucLoginV1")
    } else {
        (TAJIDUO_APP_VERSION, "ucLoginV2")
    };
    let headers = HashMap::from([
        ("deviceId".to_string(), device_id.to_string()),
        ("Authorization".to_string(), String::new()),
        ("appVersion".to_string(), ver.to_string()),
        ("uid".to_string(), "0".to_string()),
        ("debug-uid".to_string(), "3".to_string()),
        ("ds".to_string(), crypto::make_ds(ver, TAJIDUO_DS_SECRET)),
    ]);
    let form = HashMap::from([
        ("token".to_string(), tiger_token.to_string()),
        ("userIdentity".to_string(), tiger_user_id.to_string()),
        ("appId".to_string(), TAJIDUO_APP_ID_UC.to_string()),
    ]);
    let res = request_json("POST", &tajiduo_bbs_url(key), &HashMap::new(), &form, &headers)?;
    if let Some(e) = classify(&res) {
        return Err(e);
    }
    let data = res
        .payload
        .as_ref()
        .and_then(|p| p.get("data").cloned())
        .unwrap_or(serde_json::Value::Null);
    let access_token = payload_string(&data, "accessToken");
    if access_token.is_empty() {
        return Err(tajiduo_err("api_error", "用户中心登录未返回 accessToken", res.status));
    }
    let mut cred = TajiduoCredential {
        access_token,
        refresh_token: payload_string(&data, "refreshToken"),
        uid: payload_string(&data, "uid"),
        protocol: protocol.to_string(),
        ..Default::default()
    };
    if cred.uid.is_empty() {
        if let Some(v) = data.get("uid").and_then(|u| u.as_f64()) {
            cred.uid = format!("{}", v as i64);
        }
    }
    Ok(cred)
}

#[derive(Debug, Clone, Default)]
pub struct GameRole {
    pub role_id: String,
    pub role_name: String,
}

/// 取异环角色（gameId=1289）
pub fn get_game_roles(
    access_token: &str,
    uid: &str,
    device_id: &str,
) -> Result<Vec<GameRole>, TajiduoError> {
    let mut params = HashMap::new();
    params.insert("gameId".to_string(), TAJIDUO_GAME_ID.to_string());
    let res = request_json(
        "GET",
        &tajiduo_bbs_url("getGameRoles"),
        &params,
        &HashMap::new(),
        &auth_headers(access_token, uid, device_id),
    )?;
    if let Some(e) = classify(&res) {
        return Err(e);
    }
    let payload = res.payload.unwrap_or(serde_json::Value::Null);
    let mut raw_list: Vec<serde_json::Value> = payload
        .get("data")
        .and_then(|d| d.get("roles"))
        .and_then(|r| r.as_array())
        .cloned()
        .unwrap_or_default();
    if raw_list.is_empty() {
        raw_list = payload
            .get("data")
            .and_then(|d| d.as_array())
            .cloned()
            .unwrap_or_default();
    }
    let mut out = Vec::new();
    for item in raw_list {
        let Some(r) = item.as_object() else { continue };
        let game_id = match r.get("gameId") {
            Some(serde_json::Value::String(s)) => s.clone(),
            Some(serde_json::Value::Number(n)) => (n.as_f64().unwrap_or(0.0) as i64).to_string(),
            _ => String::new(),
        };
        if game_id != TAJIDUO_GAME_ID {
            continue;
        }
        let obj = serde_json::Value::Object(r.clone());
        let mut role_id = payload_string(&obj, "roleId");
        if role_id.is_empty() {
            role_id = payload_string(&obj, "roleid");
            if role_id.is_empty() {
                if let Some(v) = r.get("roleId").and_then(|v| v.as_f64()) {
                    role_id = (v as i64).to_string();
                }
            }
        }
        let mut role_name = payload_string(&obj, "roleName");
        if role_name.is_empty() {
            role_name = payload_string(&obj, "rolename");
        }
        if role_id.is_empty() && role_name.is_empty() {
            continue;
        }
        out.push(GameRole { role_id, role_name });
    }
    Ok(out)
}

/// 完整登录：短信验证码 → 用户中心 → 取角色
pub fn login_with_code(
    session: &AuthSession,
    code: &str,
    skip_check: bool,
) -> Result<TajiduoCredential, TajiduoError> {
    let (tiger_token, tiger_user_id, variant) =
        sms_login(&session.phone, code, &session.device_id, skip_check)?;
    let mut login: Option<TajiduoCredential> = None;
    // V1 下发 refreshToken，可自动续期；失败回落 V2
    if let Ok(v1) = uc_login(&tiger_token, &tiger_user_id, &session.device_id, "v1") {
        if !v1.refresh_token.is_empty() {
            login = Some(v1);
        }
    }
    let login = match login {
        Some(l) => l,
        None => uc_login(&tiger_token, &tiger_user_id, &session.device_id, "v2")?,
    };
    let roles = get_game_roles(&login.access_token, &login.uid, &session.device_id)?;
    let role = roles.first().cloned().unwrap_or_default();
    Ok(TajiduoCredential {
        uid: login.uid.clone(),
        access_token: login.access_token.clone(),
        refresh_token: login.refresh_token.clone(),
        device_id: session.device_id.clone(),
        role_id: role.role_id,
        role_name: role.role_name,
        protocol: login.protocol.clone(),
        obtained_at: chrono::Utc::now().timestamp_millis(),
        login_variant: variant,
    })
}

/// 用 refreshToken 换新凭证（走 V1 + legacyAppVersion，轮换制）
pub fn refresh_credential(cred: &TajiduoCredential) -> Result<TajiduoCredential, TajiduoError> {
    let ver = TAJIDUO_LEGACY_VERSION;
    let headers = HashMap::from([
        ("Accept".to_string(), "application/json, text/plain, */*".to_string()),
        ("deviceId".to_string(), cred.device_id.clone()),
        ("Authorization".to_string(), cred.refresh_token.clone()),
        ("appVersion".to_string(), ver.to_string()),
        ("uid".to_string(), cred.uid.clone()),
        ("debug-uid".to_string(), "3".to_string()),
        ("ds".to_string(), crypto::make_ds(ver, TAJIDUO_DS_SECRET)),
    ]);
    let res = request_json("POST", &tajiduo_bbs_url("refreshV1"), &HashMap::new(), &HashMap::new(), &headers)?;
    if res.status == 401 || res.status == 402 {
        return Err(tajiduo_err("refresh_expired", "refreshToken 已失效，需要重新短信登录", res.status));
    }
    if let Some(e) = classify(&res) {
        return Err(e);
    }
    let data = res
        .payload
        .as_ref()
        .and_then(|p| p.get("data").cloned())
        .unwrap_or(serde_json::Value::Null);
    let access_token = payload_string(&data, "accessToken");
    let refresh_token = payload_string(&data, "refreshToken");
    if access_token.is_empty() || refresh_token.is_empty() {
        return Err(tajiduo_err("protocol_changed", "刷新凭证未返回 accessToken/refreshToken", res.status));
    }
    let mut out = cred.clone();
    out.access_token = access_token;
    out.refresh_token = refresh_token;
    let uid = payload_string(&data, "uid");
    if !uid.is_empty() {
        out.uid = uid;
    }
    out.obtained_at = chrono::Utc::now().timestamp_millis();
    Ok(out)
}

/// 读：官方抽卡聚合统计 + 稀有出货明细（非逐抽流水）
pub fn fetch_gacha_raw(cred: &TajiduoCredential) -> Result<serde_json::Value, TajiduoError> {
    let mut params = HashMap::new();
    params.insert("roleId".to_string(), cred.role_id.clone());
    let res = request_json(
        "GET",
        &tajiduo_bbs_url("gacha"),
        &params,
        &HashMap::new(),
        &auth_headers(&cred.access_token, &cred.uid, &cred.device_id),
    )?;
    if let Some(e) = classify(&res) {
        return Err(e);
    }
    let data = res
        .payload
        .as_ref()
        .and_then(|p| p.get("data").cloned())
        .unwrap_or(serde_json::Value::Null);
    if !data.get("gachaDetails").map(|d| d.is_array()).unwrap_or(false) {
        return Err(tajiduo_err("api_error", "gacha 未返回 gachaDetails 列表", res.status));
    }
    Ok(data)
}

/// 读：角色/弧盘字典（charid → 名称），失败返回空由上层降级
pub fn fetch_item_names(cred: &TajiduoCredential) -> HashMap<String, String> {
    let mut params = HashMap::new();
    params.insert("roleId".to_string(), cred.role_id.clone());
    let Ok(res) = request_json(
        "GET",
        &tajiduo_bbs_url("characters"),
        &params,
        &HashMap::new(),
        &auth_headers(&cred.access_token, &cred.uid, &cred.device_id),
    ) else {
        return HashMap::new();
    };
    if classify(&res).is_some() {
        return HashMap::new();
    }
    let mut out: HashMap<String, String> = HashMap::new();
    let role_markers = ["elementType", "quality", "alev", "awakenLev", "citySkills"];
    fn walk(
        node: &serde_json::Value,
        out: &mut HashMap<String, String>,
        role_markers: &[&str],
    ) {
        match node {
            serde_json::Value::Array(arr) => {
                for item in arr {
                    walk(item, out, role_markers);
                }
            }
            serde_json::Value::Object(map) => {
                let id = map.get("id").and_then(|v| v.as_str()).unwrap_or("");
                let name = map.get("name").and_then(|v| v.as_str()).unwrap_or("");
                if !id.is_empty() && !name.trim().is_empty() {
                    let has_marker = role_markers.iter().any(|k| map.contains_key(*k));
                    if id.starts_with("fork_") || (is_numeric(id) && has_marker) {
                        out.entry(id.to_string()).or_insert_with(|| name.trim().to_string());
                    }
                }
                for val in map.values() {
                    walk(val, out, role_markers);
                }
            }
            _ => {}
        }
    }
    if let Some(data) = res.payload.as_ref().and_then(|p| p.get("data")) {
        walk(data, &mut out, &role_markers);
    }
    out
}

fn is_numeric(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())
}
