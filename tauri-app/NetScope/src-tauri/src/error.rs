use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("无效参数: {0}")]
    InvalidInput(String),

    #[error("网络错误: {0}")]
    Network(String),

    #[error("权限不足: {0}")]
    PermissionDenied(String),

    #[error("数据库错误: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("IO 错误: {0}")]
    Io(#[from] std::io::Error),

    #[error("序列化错误: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("扫描任务错误: {0}")]
    Scan(String),

    #[allow(dead_code)]
    #[error("超时")]
    Timeout,

    #[error("任务未找到: {0}")]
    TaskNotFound(String),
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidInput(_) => "INVALID_INPUT",
            Self::Network(_) => "NETWORK_ERROR",
            Self::PermissionDenied(_) => "PERMISSION_DENIED",
            Self::Database(_) => "DATABASE_ERROR",
            Self::Io(_) => "IO_ERROR",
            Self::Serialization(_) => "SERIALIZATION_ERROR",
            Self::Scan(_) => "SCAN_ERROR",
            Self::Timeout => "TIMEOUT",
            Self::TaskNotFound(_) => "TASK_NOT_FOUND",
        }
    }
}

pub type AppResult<T> = Result<T, AppError>;

impl Serialize for AppError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("AppError", 2)?;
        state.serialize_field("code", &self.code())?;
        state.serialize_field("message", &self.to_string())?;
        state.end()
    }
}
