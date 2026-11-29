//! 配置版本迁移。当前为 v1（首版）；后续新增版本时在此逐步升级。

use crate::errors::AppError;
use crate::models::{CURRENT_CONFIG_VERSION, WorkspaceConfig};

pub fn migrate(mut config: WorkspaceConfig) -> Result<WorkspaceConfig, AppError> {
    if config.version > CURRENT_CONFIG_VERSION {
        return Err(AppError::ConfigLoad(format!(
            "配置版本 {} 高于当前支持的版本 {}，请升级程序后再使用该配置。",
            config.version, CURRENT_CONFIG_VERSION
        )));
    }

    // v1 → v1：无需迁移。未来版本在此按 (from, to) 逐步升级。
    config.version = CURRENT_CONFIG_VERSION;
    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn higher_version_is_rejected() {
        let config = WorkspaceConfig {
            version: 99,
            terminal: Default::default(),
            log_level: "Information".to_string(),
            show_console: false,
            workspaces: Vec::new(),
        };
        assert!(migrate(config).is_err());
    }

    #[test]
    fn current_version_passes() {
        let config = WorkspaceConfig {
            version: 1,
            terminal: Default::default(),
            log_level: "Information".to_string(),
            show_console: false,
            workspaces: Vec::new(),
        };
        assert_eq!(migrate(config).unwrap().version, CURRENT_CONFIG_VERSION);
    }
}
