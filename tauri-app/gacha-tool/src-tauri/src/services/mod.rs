//! services 层：与 Go 版 gacha-wails3/services 逐文件对应的业务模块。
//! UI（Tauri）只通过 hub 回调与 ipc 调度器交互。

pub mod backup;
pub mod config;
pub mod constants;
pub mod database;
pub mod gacha;
pub mod home;
pub mod hub;
pub mod kurosign;
pub mod logger;
pub mod network;
pub mod paths;
pub mod stats;
pub mod tajiduo;
pub mod types;
pub mod updater;
pub mod util;
pub mod yhdb;
