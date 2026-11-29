//! TermLauncher 领域逻辑（不依赖 Tauri）。
//!
//! 与 WPF 版 `Workspace.Core` + `Workspace.Infrastructure` 对应：
//! - `models`：领域模型与序列化格式；
//! - `config`：默认配置、版本迁移、宽松 JSON 解析、配置存取与备份；
//! - `validation`：工作区 / 配置校验；
//! - `init_script`：pwsh / cmd 初始化命令构造；
//! - `terminal`：wt 参数构造、wt.exe 定位、进程启动；
//! - `service`：启动编排与配置业务；
//! - `logging`：文件日志 + 内存缓冲；
//! - `paths` / `platform`：数据目录与系统可执行文件定位。

pub mod config;
pub mod console;
pub mod errors;
pub mod init_script;
pub mod logging;
pub mod models;
pub mod paths;
pub mod platform;
pub mod service;
pub mod terminal;
pub mod validation;
