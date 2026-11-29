//! services/kurosign.rs —— 对应 Go services/kurosign.go。
//! 库街区（KuroBBS）每日签到：findRoleList → encourage/signIn/v2 → user/signIn。

use crate::services::config;
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;

const KURO_BASE_URL: &str = "https://api.kurobbs.com/";
const KURO_DEVCODE: &str = "7RZBJFjbQtIR9mD1Dy4WRPa3rKgbvVoz";
const KURO_DISTINCT_ID: &str = "194d152b7d210ac-0c44b0b5b76d33-26011b51-1852812-194d152b7d31590";
const KURO_VERSION: &str = "2.10.2";

/// 签到结果（供 UI 展示）
#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KuroSignResult {
    pub success: bool,
    pub message: String,
    pub role_name: String,
    pub encourage_msg: String,
    pub general_msg: String,
    pub already_done: bool,
}

/// 库街区响应包装 {code,msg,success,traceId,data}
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct KuroResp {
    pub code: i64,
    pub msg: String,
    pub success: bool,
    #[serde(rename = "traceId")]
    pub trace_id: String,
    pub data: Value,
}

/// 角色（findRoleList data 项）
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct KuroRole {
    pub game_id: i64,
    pub server_id: String,
    pub role_id: String,
    pub user_id: String,
    pub role_name: String,
}

/// 库街区公共请求头
fn kuro_headers(token: &str) -> HashMap<String, String> {
    HashMap::from([
        ("Content-Type".to_string(), "application/x-www-form-urlencoded;charset=UTF-8".to_string()),
        ("devcode".to_string(), KURO_DEVCODE.to_string()),
        ("distinct_id".to_string(), KURO_DISTINCT_ID.to_string()),
        ("source".to_string(), "h5".to_string()),
        ("version".to_string(), KURO_VERSION.to_string()),
        ("token".to_string(), token.to_string()),
    ])
}

/// 调一个库街区接口，解析公共包装
fn kuro_post(path: &str, token: &str, form: &HashMap<String, String>) -> Result<KuroResp, String> {
    // network::post_form 自带 Content-Type（charset=utf-8），与库街区的
    // x-www-form-urlencoded;charset=UTF-8 语义一致，此处只传其余头。
    let mut headers = kuro_headers(token);
    headers.remove("Content-Type");
    crate::services::network::post_form::<KuroResp>(&format!("{KURO_BASE_URL}{path}"), form, &headers)
}

/// KuroSignIn 执行完整签到流程（token 取自 Config_KuroToken）
pub fn kuro_sign_in() -> KuroSignResult {
    kuro_sign_in_with_token(&config::get_config_value("Config_KuroToken"))
}

fn kuro_sign_in_with_token(token: &str) -> KuroSignResult {
    let mut res = KuroSignResult::default();
    if token.trim().is_empty() {
        res.message = "未配置库街区 token，请在下方填入后签到".into();
        return res;
    }

    // 1. 角色列表
    let roles = match kuro_roles(token) {
        Ok(r) => r,
        Err(e) => {
            res.message = format!("获取角色失败: {e}");
            return res;
        }
    };
    if !roles.is_empty() {
        let role = &roles[0];
        res.role_name = role.role_name.clone();
        let mut game_id = role.game_id;
        if game_id == 0 {
            game_id = 2;
        }
        let month = chrono::Local::now().format("%m").to_string();
        let mut form = HashMap::new();
        form.insert("gameId".to_string(), game_id.to_string());
        form.insert("serverId".to_string(), role.server_id.clone());
        form.insert("roleId".to_string(), role.role_id.clone());
        form.insert("userId".to_string(), role.user_id.clone());
        form.insert("reqMonth".to_string(), month);
        match kuro_post("encourage/signIn/v2", token, &form) {
            Err(e) => res.encourage_msg = format!("请求失败: {e}"),
            Ok(enc) => {
                res.encourage_msg = enc.msg.clone();
                res.success = enc.success;
            }
        }
    }

    // 2. 通用签到（与 magic 版一致：鼓励签到后总是执行）
    let mut gen_form = HashMap::new();
    gen_form.insert("gameId".to_string(), "2".to_string());
    match kuro_post("user/signIn", token, &gen_form) {
        Err(e) => res.general_msg = format!("请求失败: {e}"),
        Ok(gen) => {
            res.general_msg = gen.msg.clone();
            if !res.success {
                res.success = gen.success;
            }
        }
    }

    if res.success {
        res.message = "签到成功".into();
        res.already_done = res.encourage_msg.contains("已签") || res.general_msg.contains("已签");
    } else {
        res.message = "签到失败".into();
        if !res.encourage_msg.is_empty() {
            res.message += &format!("（鼓励: {}）", res.encourage_msg);
        }
        if !res.general_msg.is_empty() {
            res.message += &format!("（通用: {}）", res.general_msg);
        }
    }
    res
}

/// 取角色列表（gameId=3 与 magic 版一致）
fn kuro_roles(token: &str) -> Result<Vec<KuroRole>, String> {
    let mut form = HashMap::new();
    form.insert("gameId".to_string(), "3".to_string());
    let resp = kuro_post("user/role/findRoleList", token, &form)?;
    if resp.data.is_null() {
        return Ok(Vec::new());
    }
    serde_json::from_value(resp.data).map_err(|e| format!("角色解析失败: {e}"))
}
