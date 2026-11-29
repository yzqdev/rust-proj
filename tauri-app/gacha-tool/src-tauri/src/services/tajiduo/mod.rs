//! services/tajiduo —— 异环（塔吉多 gameId=1289）模块。
//! adapter.rs 协议适配 / crypto.rs 签名加密 / gacha.rs 归一化 /
//! service.rs 业务编排 / store.rs 凭证持久化（DPAPI + SQLite）。

pub mod adapter;
pub mod crypto;
pub mod gacha;
pub mod service;
pub mod store;
