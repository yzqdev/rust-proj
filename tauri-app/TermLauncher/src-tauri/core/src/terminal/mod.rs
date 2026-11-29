//! Windows Terminal 交互层：参数构造、wt.exe 定位与进程启动。

pub mod args;
mod service;

pub use service::{TerminalLauncher, WindowsTerminalService, open_directory};

use crate::models::TerminalCommand;
use serde::Serialize;

/// 单个 Windows Terminal Tab 的启动描述（由 WorkspaceDefinition 投影而来）。
#[derive(Debug, Clone, PartialEq)]
pub struct TerminalTabSpec {
    pub title: String,
    pub working_directory: String,
    pub shell: String,
    pub shell_arguments: Option<String>,
    pub commands: Vec<TerminalCommand>,
}

/// Windows Terminal 可用性检测结果。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalAvailability {
    pub is_available: bool,
    pub executable_path: Option<String>,
    pub reason: Option<String>,
}

/// 一次 wt 启动的结果，参数数组用于日志与诊断。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalLaunchResult {
    pub success: bool,
    pub executable_path: Option<String>,
    pub process_id: Option<u32>,
    pub exit_code: Option<i32>,
    pub error: Option<String>,
    pub arguments: Vec<String>,
}

impl TerminalLaunchResult {
    pub fn failure(message: impl Into<String>) -> Self {
        Self {
            success: false,
            executable_path: None,
            process_id: None,
            exit_code: None,
            error: Some(message.into()),
            arguments: Vec::new(),
        }
    }
}
