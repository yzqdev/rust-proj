//! tajiduo/store.rs —— 对应 Go services/tajiduo_store.go + tajiduo_store_windows.go。
//! 塔吉多凭证持久化：accessToken/refreshToken 用系统加密（Windows DPAPI）后存入
//! SQLite(YhAccounts)，明文不落盘。
//!
//! 与 Electron safeStorage(Windows) 完全兼容：Chromium os_crypt 格式——
//! 密文 = "v10" + nonce(12) + AES-256-GCM(ct||tag)，
//! key 存于 userData 目录 Local State 的 os_crypt.encrypted_key
//! （base64("DPAPI" + CryptProtectData(key))，与当前用户绑定）。

use crate::services::database;
use base64::Engine as _;
use rusqlite::Connection as _ConnectionUnused;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[allow(dead_code)]
type _ConnPlaceholder = _ConnectionUnused;


/// YhAccounts 行
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct YhAccountRow {
    #[serde(rename = "Id")]
    pub id: String,
    #[serde(rename = "PhoneMask")]
    pub phone_mask: String,
    #[serde(rename = "Uid")]
    pub uid: String,
    #[serde(rename = "AccessTokenEnc")]
    pub access_token_enc: String,
    #[serde(rename = "RefreshTokenEnc")]
    pub refresh_token_enc: String,
    #[serde(rename = "DeviceId")]
    pub device_id: String,
    #[serde(rename = "RoleId")]
    pub role_id: String,
    #[serde(rename = "RoleName")]
    pub role_name: String,
    #[serde(rename = "Protocol")]
    pub protocol: String,
    #[serde(rename = "ObtainedAt")]
    pub obtained_at: i64,
    #[serde(rename = "Remark")]
    pub remark: String,
}

/// 账号摘要（不含任何 token）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountSummary {
    pub id: String,
    #[serde(rename = "phoneMask")]
    pub phone_mask: String,
    pub uid: String,
    #[serde(rename = "roleId")]
    pub role_id: String,
    #[serde(rename = "roleName")]
    pub role_name: String,
    pub protocol: String,
    #[serde(rename = "obtainedAt")]
    pub obtained_at: i64,
    pub remark: String,
}

/// 发给界面的会话摘要（不含手机号/设备号）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthSessionInfo {
    #[serde(rename = "sessionId")]
    pub session_id: String,
    #[serde(rename = "phoneMask")]
    pub phone_mask: String,
    #[serde(rename = "cooldownSec")]
    pub cooldown_sec: i64,
    #[serde(rename = "expiresIn")]
    pub expires_in: i64,
}

static LEGACY_MIGRATED: OnceLock<()> = OnceLock::new();

fn ensure_legacy_migrated() {
    if LEGACY_MIGRATED.get().is_none() {
        crate::services::yhdb::migrate_legacy_json_to_db();
        let _ = LEGACY_MIGRATED.set(());
    }
}

/// 手机号脱敏：138****1234
pub fn mask_phone(phone: &str) -> String {
    let digits = keep_digits(phone);
    if digits.len() >= 7 {
        format!("{}****{}", &digits[..3], &digits[digits.len() - 4..])
    } else {
        "****".to_string()
    }
}

pub fn keep_digits(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_digit()).collect()
}

pub fn credential_id(cred: &super::adapter::TajiduoCredential) -> String {
    let id = if cred.uid.is_empty() { "uid".to_string() } else { cred.uid.clone() };
    let dev = if cred.device_id.len() >= 8 {
        cred.device_id[..8].to_string()
    } else {
        cred.device_id.clone()
    };
    format!("{id}_{dev}")
}

fn to_stored(cred: &super::adapter::TajiduoCredential, phone_mask: &str, remark: &str) -> Result<YhAccountRow, String> {
    let access_token_enc = dpapi_encrypt(&cred.access_token)?;
    let refresh_token_enc = dpapi_encrypt(&cred.refresh_token)?;
    Ok(YhAccountRow {
        id: credential_id(cred),
        phone_mask: phone_mask.to_string(),
        uid: cred.uid.clone(),
        access_token_enc,
        refresh_token_enc,
        device_id: cred.device_id.clone(),
        role_id: cred.role_id.clone(),
        role_name: cred.role_name.clone(),
        protocol: cred.protocol.clone(),
        obtained_at: cred.obtained_at,
        remark: remark.to_string(),
    })
}

fn account_summary_of(r: &YhAccountRow) -> AccountSummary {
    AccountSummary {
        id: r.id.clone(),
        phone_mask: r.phone_mask.clone(),
        uid: r.uid.clone(),
        role_id: r.role_id.clone(),
        role_name: r.role_name.clone(),
        protocol: r.protocol.clone(),
        obtained_at: r.obtained_at,
        remark: r.remark.clone(),
    }
}

/// 保存新凭证（登录成功后调用）
pub fn save_credential(
    cred: &super::adapter::TajiduoCredential,
    phone: &str,
    remark: &str,
) -> Result<AccountSummary, String> {
    ensure_legacy_migrated();
    let mask = mask_phone(phone);
    let remark = if remark.is_empty() { mask.clone() } else { remark.to_string() };
    let stored = to_stored(cred, &mask, &remark)?;
    yh_upsert_account(&stored);
    Ok(account_summary_of(&stored))
}

/// 轮换后更新凭证（新 token 立即回写，旧值随即作废）
pub fn update_credential(cred: &super::adapter::TajiduoCredential) -> Result<(), String> {
    ensure_legacy_migrated();
    let id = credential_id(cred);
    let Some(mut updated) = yh_get_account(&id) else {
        return Err("凭证不存在，无法更新".into());
    };
    updated.access_token_enc = dpapi_encrypt(&cred.access_token)?;
    updated.refresh_token_enc = dpapi_encrypt(&cred.refresh_token)?;
    updated.uid = cred.uid.clone();
    updated.role_id = cred.role_id.clone();
    updated.role_name = cred.role_name.clone();
    updated.protocol = cred.protocol.clone();
    updated.obtained_at = cred.obtained_at;
    yh_upsert_account(&updated);
    Ok(())
}

/// 列出账号摘要（不含任何 token）
pub fn list_stored_accounts() -> Vec<AccountSummary> {
    ensure_legacy_migrated();
    yh_get_all_accounts().iter().map(account_summary_of).collect()
}

/// 读取完整凭证（含明文 token，仅内部使用）；解密失败会写日志
pub fn load_credential(id: &str) -> Option<super::adapter::TajiduoCredential> {
    ensure_legacy_migrated();
    let stored = yh_get_account(id)?;
    let access_token = match dpapi_decrypt(&stored.access_token_enc) {
        Ok(t) => t,
        Err(e) => {
            crate::log_warnf!("yihuan", "凭证解密失败(accessToken): {e}");
            return None;
        }
    };
    let refresh_token = match dpapi_decrypt(&stored.refresh_token_enc) {
        Ok(t) => t,
        Err(e) => {
            crate::log_warnf!("yihuan", "凭证解密失败(refreshToken): {e}");
            return None;
        }
    };
    Some(super::adapter::TajiduoCredential {
        uid: stored.uid,
        access_token,
        refresh_token,
        device_id: stored.device_id,
        role_id: stored.role_id,
        role_name: stored.role_name,
        protocol: stored.protocol,
        obtained_at: stored.obtained_at,
        login_variant: String::new(),
    })
}

/// 删除账号
pub fn delete_stored_account(id: &str) {
    ensure_legacy_migrated();
    yh_delete_account(id);
}

pub fn yh_delete_account(id: &str) {
    database::with_core_db(|conn| {
        let _ = conn.execute("DELETE FROM \"YhAccounts\" WHERE \"Id\"=?1", [id]);
    });
}

// ---------------- SQLite 读写（走核心库连接） ----------------

const YH_ACCOUNT_COLS: &str = "\"Id\",\"PhoneMask\",\"Uid\",\"AccessTokenEnc\",\"RefreshTokenEnc\",\"DeviceId\",\"RoleId\",\"RoleName\",\"Protocol\",\"ObtainedAt\",\"Remark\"";

fn scan_account(row: &rusqlite::Row) -> rusqlite::Result<YhAccountRow> {
    Ok(YhAccountRow {
        id: row.get(0)?,
        phone_mask: row.get(1)?,
        uid: row.get(2)?,
        access_token_enc: row.get(3)?,
        refresh_token_enc: row.get(4)?,
        device_id: row.get(5)?,
        role_id: row.get(6)?,
        role_name: row.get(7)?,
        protocol: row.get(8)?,
        obtained_at: row.get(9)?,
        remark: row.get(10)?,
    })
}

pub fn yh_get_all_accounts() -> Vec<YhAccountRow> {
    database::with_core_db(|conn| {
        let Ok(mut stmt) = conn.prepare(&format!("SELECT {YH_ACCOUNT_COLS} FROM \"YhAccounts\"")) else {
            return Vec::new();
        };
        let collected = match stmt.query_map([], scan_account) {
            Ok(rows) => rows.flatten().collect(),
            Err(_) => Vec::new(),
        };
        collected
    })
}

pub fn yh_get_account(id: &str) -> Option<YhAccountRow> {
    database::with_core_db(|conn| {
        let sql = format!("SELECT {YH_ACCOUNT_COLS} FROM \"YhAccounts\" WHERE \"Id\"=?1");
        conn.query_row(&sql, [id], scan_account).ok()
    })
}

pub fn yh_upsert_account(acc: &YhAccountRow) {
    database::with_core_db(|conn| {
        let _ = conn.execute(
            "INSERT INTO \"YhAccounts\" (\"Id\",\"PhoneMask\",\"Uid\",\"AccessTokenEnc\",\"RefreshTokenEnc\",\"DeviceId\",\"RoleId\",\"RoleName\",\"Protocol\",\"ObtainedAt\",\"Remark\")
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)
             ON CONFLICT(\"Id\") DO UPDATE SET
             \"PhoneMask\"=excluded.\"PhoneMask\",\"Uid\"=excluded.\"Uid\",\"AccessTokenEnc\"=excluded.\"AccessTokenEnc\",
             \"RefreshTokenEnc\"=excluded.\"RefreshTokenEnc\",\"DeviceId\"=excluded.\"DeviceId\",\"RoleId\"=excluded.\"RoleId\",
             \"RoleName\"=excluded.\"RoleName\",\"Protocol\"=excluded.\"Protocol\",\"ObtainedAt\"=excluded.\"ObtainedAt\",\"Remark\"=excluded.\"Remark\"",
            rusqlite::params![
                acc.id, acc.phone_mask, acc.uid, acc.access_token_enc, acc.refresh_token_enc,
                acc.device_id, acc.role_id, acc.role_name, acc.protocol, acc.obtained_at, acc.remark
            ],
        );
    });
}

// ---------------- Chromium os_crypt 兼容加密（Windows DPAPI） ----------------

/// userData 目录名候选：打包版 productName 与开发版 package.json name
const OS_CRYPT_APP_DIRS: [&str; 2] = ["GachaTool", "gachatool"];

static OS_CRYPT_KEY: OnceLock<Result<Vec<u8>, String>> = OnceLock::new();

pub fn dpapi_encrypt(text: &str) -> Result<String, String> {
    let key = os_crypt_key()?;
    let nonce: [u8; 12] = rand::random();
    let sealed = aes_gcm_seal(&key, &nonce, text.as_bytes())?;
    let mut out = Vec::with_capacity(3 + 12 + sealed.len());
    out.extend_from_slice(b"v10");
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&sealed);
    Ok(base64::engine::general_purpose::STANDARD.encode(out))
}

pub fn dpapi_decrypt(enc: &str) -> Result<String, String> {
    let raw = base64::engine::general_purpose::STANDARD
        .decode(enc)
        .map_err(|e| e.to_string())?;
    if raw.len() > 3 && &raw[..3] == b"v10" {
        let key = os_crypt_key()?;
        if raw.len() < 3 + 12 {
            return Err("密文长度不足".into());
        }
        let nonce = &raw[3..15];
        let body = &raw[15..];
        let plain = aes_gcm_open(&key, nonce, body)?;
        return String::from_utf8(plain).map_err(|e| e.to_string());
    }
    // 无 v10 前缀：回退为裸 DPAPI 密文（保留兼容）
    let plain = dpapi_unprotect(&raw)?;
    String::from_utf8(plain).map_err(|e| e.to_string())
}

/// 取（或初始化）os_crypt 主密钥
fn os_crypt_key() -> Result<Vec<u8>, String> {
    OS_CRYPT_KEY
        .get_or_init(load_or_create_os_crypt_key)
        .clone()
}

fn load_or_create_os_crypt_key() -> Result<Vec<u8>, String> {
    let Ok(app_data) = std::env::var("APPDATA") else {
        return Err("APPDATA 环境变量不可用".into());
    };
    for name in OS_CRYPT_APP_DIRS {
        let path = std::path::Path::new(&app_data).join(name).join("Local State");
        if let Ok(key) = read_local_state_key(&path) {
            return Ok(key);
        }
    }
    // 没有可用的既有密钥：生成新密钥并写入第一个候选目录的 Local State
    let key: [u8; 32] = rand::random();
    let dir = std::path::Path::new(&app_data)
        .join(OS_CRYPT_APP_DIRS[0])
        .join("Local State");
    write_local_state_key(&dir, &key)?;
    crate::log_infof!("yihuan", "未找到 Electron 版 os_crypt 密钥，已初始化新密钥: {}", dir.display());
    Ok(key.to_vec())
}

/// 从 Local State 读取 os_crypt.encrypted_key 并 DPAPI 解密
fn read_local_state_key(path: &std::path::Path) -> Result<Vec<u8>, String> {
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    #[derive(Deserialize, Default)]
    #[serde(default)]
    struct LocalState {
        os_crypt: OsCrypt,
    }
    #[derive(Deserialize, Default)]
    #[serde(default)]
    struct OsCrypt {
        encrypted_key: String,
    }
    let state: LocalState = serde_json::from_slice(&data).map_err(|e| e.to_string())?;
    if state.os_crypt.encrypted_key.is_empty() {
        return Err("Local State 中无 os_crypt.encrypted_key".into());
    }
    let mut blob = base64::engine::general_purpose::STANDARD
        .decode(state.os_crypt.encrypted_key)
        .map_err(|e| e.to_string())?;
    if blob.len() > 5 && &blob[..5] == b"DPAPI" {
        blob = blob[5..].to_vec();
    }
    dpapi_unprotect(&blob)
}

/// 把密钥以 Chromium 格式写回 Local State（保留既有字段）
fn write_local_state_key(path: &std::path::Path, key: &[u8]) -> Result<(), String> {
    let mut state: serde_json::Value = std::fs::read(path)
        .ok()
        .and_then(|d| serde_json::from_slice(&d).ok())
        .unwrap_or_else(|| serde_json::json!({}));
    let blob = dpapi_protect(key).ok_or("DPAPI 加密失败")?;
    let blob_b64 = base64::engine::general_purpose::STANDARD.encode(blob);
    state["os_crypt"] = serde_json::json!({ "encrypted_key": blob_b64 });
    let out = serde_json::to_vec(&state).map_err(|e| e.to_string())?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, out).map_err(|e| e.to_string())
}

// ---------------- AES-256-GCM（RustCrypto） ----------------

fn aes_gcm_seal(key: &[u8], nonce: &[u8], plain: &[u8]) -> Result<Vec<u8>, String> {
    use aes_gcm_compat::{Aead, Aes256Gcm, KeyInit, Nonce};
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|e| e.to_string())?;
    let nonce = Nonce::from_slice(nonce);
    cipher
        .encrypt(nonce, plain)
        .map_err(|e| e.to_string())
}

fn aes_gcm_open(key: &[u8], nonce: &[u8], sealed: &[u8]) -> Result<Vec<u8>, String> {
    use aes_gcm_compat::{Aead, Aes256Gcm, KeyInit, Nonce};
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|e| e.to_string())?;
    let nonce = Nonce::from_slice(nonce);
    cipher.decrypt(nonce, sealed).map_err(|e| e.to_string())
}

/// aes-gcm crate 的收敛命名空间（避免多处 use）
mod aes_gcm_compat {
    pub use aes_gcm::aead::{Aead, KeyInit};
    pub use aes_gcm::{Aes256Gcm, Nonce};
}

// ---------------- DPAPI（windows crate） ----------------

/// DPAPI 加密原始字节（失败返回 None）
#[cfg(windows)]
pub fn dpapi_protect(data: &[u8]) -> Option<Vec<u8>> {
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Cryptography::{CryptProtectData, CRYPT_INTEGER_BLOB};
    if data.is_empty() {
        return None;
    }
    unsafe {
        let input = CRYPT_INTEGER_BLOB {
            cbData: data.len() as u32,
            pbData: data.as_ptr() as *mut u8,
        };
        let mut output = CRYPT_INTEGER_BLOB::default();
        let r1 = CryptProtectData(&input, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut output);
        if r1.is_err() {
            return None;
        }
        let encrypted = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        let _ = LocalFree(Some(HLOCAL(output.pbData as *mut _)));
        Some(encrypted)
    }
}

/// DPAPI 解密原始字节
#[cfg(windows)]
pub fn dpapi_unprotect(data: &[u8]) -> Result<Vec<u8>, String> {
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Cryptography::{CryptUnprotectData, CRYPT_INTEGER_BLOB};
    if data.is_empty() {
        return Err("空密文无法解密".into());
    }
    unsafe {
        let input = CRYPT_INTEGER_BLOB {
            cbData: data.len() as u32,
            pbData: data.as_ptr() as *mut u8,
        };
        let mut output = CRYPT_INTEGER_BLOB::default();
        let r1 = CryptUnprotectData(&input, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut output);
        if r1.is_err() {
            return Err("DPAPI 解密失败".into());
        }
        let decrypted = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        let _ = LocalFree(Some(HLOCAL(output.pbData as *mut _)));
        Ok(decrypted)
    }
}

const CRYPTPROTECT_UI_FORBIDDEN: u32 = 0x1;

#[cfg(not(windows))]
pub fn dpapi_protect(_data: &[u8]) -> Option<Vec<u8>> {
    None
}

#[cfg(not(windows))]
pub fn dpapi_unprotect(_data: &[u8]) -> Result<Vec<u8>, String> {
    Err("DPAPI 仅支持 Windows".into())
}
