//! tajiduo/crypto.rs —— 对应 Go services/tajiduo_crypto.go。
//! 塔吉多协议密码学工具（移植自 nte-assistant/core/crypto.py + adapter.py）。

use aes::cipher::generic_array::GenericArray;
use aes::cipher::{BlockDecrypt, BlockEncrypt, KeyInit};
use aes::Aes128;
use base64::Engine as _;
use md5::{Digest, Md5};

/** MD5 参数签名：按 key 字典序拼接参数值，再拼 secret */
pub fn sign_params(params: &std::collections::BTreeMap<String, String>, secret: &str) -> String {
    let mut b = String::new();
    for (_, v) in params.iter() {
        b.push_str(v);
    }
    b.push_str(secret);
    let mut hasher = Md5::new();
    hasher.update(b.as_bytes());
    hex::encode(hasher.finalize())
}

/// 便捷入口：任意可迭代键值对 → BTreeMap 签名
pub fn sign_params_pairs<'a>(params: impl Iterator<Item = (&'a String, &'a String)>, secret: &str) -> String {
    let map: std::collections::BTreeMap<String, String> =
        params.map(|(k, v)| (k.clone(), v.clone())).collect();
    sign_params(&map, secret)
}

/** DS 请求头：ts,nonce,md5(ts+nonce+appVersion+dsSecret) */
pub fn make_ds(app_version: &str, ds_secret: &str) -> String {
    let ts = chrono::Utc::now().timestamp().to_string();
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut nb = [0u8; 8];
    use rand::RngCore;
    rand::rng().fill_bytes(&mut nb);
    let nonce: String = nb.iter().map(|b| CHARSET[(*b % 62) as usize] as char).collect();
    let mut hasher = Md5::new();
    hasher.update(format!("{ts}{nonce}{app_version}{ds_secret}").as_bytes());
    format!("{ts},{nonce},{}", hex::encode(hasher.finalize()))
}

/**
 * AES-128-ECB 加密 + Base64（短信登录手机号/验证码）。
 * 对齐 Python aes_ecb_b64：key = secret 末尾 16 字符，PKCS#7 padding。
 * ECB 模式用 aes crate 手工分块实现（每块独立加密，无 IV）。
 */
pub fn aes_ecb_b64(text: &str, secret: &str) -> Result<String, String> {
    let key = last_16_bytes(secret.as_bytes());
    let cipher = Aes128::new_from_slice(&key).map_err(|e| e.to_string())?;
    let data = text.as_bytes();
    let pad_len = 16 - (data.len() % 16);
    let mut buf = Vec::with_capacity(data.len() + pad_len);
    buf.extend_from_slice(data);
    buf.resize(data.len() + pad_len, pad_len as u8);
    for chunk in buf.chunks_mut(16) {
        let block = GenericArray::from_mut_slice(chunk);
        cipher.encrypt_block(block);
    }
    Ok(base64::engine::general_purpose::STANDARD.encode(buf))
}

/// AES-128-ECB 解密（Base64 输入）——当前协议未用到，保留对称实现
#[allow(dead_code)]
pub fn aes_ecb_un_b64(text_b64: &str, secret: &str) -> Result<String, String> {
    let key = last_16_bytes(secret.as_bytes());
    let cipher = Aes128::new_from_slice(&key).map_err(|e| e.to_string())?;
    let mut data = base64::engine::general_purpose::STANDARD
        .decode(text_b64)
        .map_err(|e| e.to_string())?;
    if data.is_empty() || data.len() % 16 != 0 {
        return Err("invalid ciphertext length".into());
    }
    for chunk in data.chunks_mut(16) {
        let block = GenericArray::from_mut_slice(chunk);
        cipher.decrypt_block(block);
    }
    // PKCS#7 unpad（与 Go unpadPKCS7 一致：pad 非法时按原样返回由上层容忍）
    let pad_len = *data.last().unwrap() as usize;
    if pad_len > 0 && pad_len <= 16 && pad_len <= data.len() {
        data.truncate(data.len() - pad_len);
    }
    String::from_utf8(data).map_err(|e| e.to_string())
}

fn last_16_bytes(secret: &[u8]) -> [u8; 16] {
    let mut key = [0u8; 16];
    if secret.len() > 16 {
        key.copy_from_slice(&secret[secret.len() - 16..]);
    } else {
        key[..secret.len()].copy_from_slice(secret);
    }
    key
}

/// 随机 hex 字符串（n 个字节 → 2n 字符）
pub fn random_hex(n: usize) -> String {
    let mut buf = vec![0u8; n];
    use rand::RngCore;
    rand::rng().fill_bytes(&mut buf);
    hex::encode(buf)
}
