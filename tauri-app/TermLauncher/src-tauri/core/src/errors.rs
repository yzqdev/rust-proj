//! 统一错误类型。所有 Tauri Command 返回 `Result<T, AppError>`，
//! 前端通过字符串消息展示；错误分类便于追踪来源。

use serde::ser::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// 配置读取失败（文件损坏、版本过高、节点缺失等）。
    #[error("配置读取失败：{0}")]
    ConfigLoad(String),

    /// 配置保存失败（校验未通过、写入失败等）。
    #[error("配置保存失败：{0}")]
    ConfigSave(String),

    /// 启动外部进程失败。
    #[error("{0}")]
    Launch(String),

    /// 文件系统操作失败。
    #[error("文件操作失败：{0}")]
    Io(String),

    /// 参数不合法或业务前置条件不满足。
    #[error("{0}")]
    InvalidArgument(String),
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl From<std::io::Error> for AppError {
    fn from(value: std::io::Error) -> Self {
        AppError::Io(value.to_string())
    }
}
