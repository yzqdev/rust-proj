//! 迁移自原 PowerShell 脚本 `Start-WindowsTerminal`（term）的默认工作区。
//! 与 WPF 版 `DefaultWorkspaceCatalog` 完全一致。

use crate::models::{
    CURRENT_CONFIG_VERSION, TerminalCommand, TerminalCommandType, TerminalOptions, WorkspaceConfig,
    WorkspaceDefinition,
};

pub fn create_default() -> WorkspaceConfig {
    WorkspaceConfig {
        version: CURRENT_CONFIG_VERSION,
        terminal: TerminalOptions::default(),
        log_level: "Information".to_string(),
        show_console: false,
        workspaces: vec![
            WorkspaceDefinition {
                id: "workbuddy".to_string(),
                name: "workbuddy".to_string(),
                description: Some("wb2api 面板服务".to_string()),
                working_directory: r"F:\deps\exes\wb2api-panel-v1.11.7-windows-amd64".to_string(),
                terminal_title: "workbuddy".to_string(),
                shell: "pwsh".to_string(),
                shell_arguments: None,
                commands: vec![TerminalCommand {
                    command_type: TerminalCommandType::Executable,
                    file_name: Some(r".\wb2api.exe".to_string()),
                    arguments: None,
                    command: None,
                }],
                environment_variables: Default::default(),
                enabled: true,
                order: 1,
                tags: Vec::new(),
            },
            WorkspaceDefinition {
                id: "qoder".to_string(),
                name: "qoder".to_string(),
                description: Some("qoder2api 代理服务".to_string()),
                working_directory: r"F:\PycharmProjects\qoder2api-hub".to_string(),
                terminal_title: "qoder".to_string(),
                shell: "pwsh".to_string(),
                shell_arguments: None,
                commands: vec![TerminalCommand {
                    command_type: TerminalCommandType::Script,
                    file_name: Some(r".\start-qoder-proxy.bat".to_string()),
                    arguments: None,
                    command: None,
                }],
                environment_variables: Default::default(),
                enabled: true,
                order: 2,
                tags: Vec::new(),
            },
            WorkspaceDefinition {
                id: "zcode".to_string(),
                name: "zcode".to_string(),
                description: Some("zcode-proxy-multi 服务".to_string()),
                working_directory: r"F:\IdeaProjects\SlackHub\AItool\zcode-proxy-multi\dist"
                    .to_string(),
                terminal_title: "zcode".to_string(),
                shell: "pwsh".to_string(),
                shell_arguments: None,
                commands: vec![TerminalCommand {
                    command_type: TerminalCommandType::Executable,
                    file_name: Some(r".\zcode-proxy-multi.exe".to_string()),
                    arguments: None,
                    command: None,
                }],
                environment_variables: Default::default(),
                enabled: true,
                order: 3,
                tags: Vec::new(),
            },
            WorkspaceDefinition {
                id: "douyin-spider".to_string(),
                name: "抖音爬虫".to_string(),
                description: Some(
                    "抖音爬虫（PowerShell Profile 函数 Start-CrawlerDouyin）".to_string(),
                ),
                working_directory: r"F:\PycharmProjects\py-proj\spider-proj\douyin-spider"
                    .to_string(),
                terminal_title: "抖音爬虫".to_string(),
                shell: "pwsh".to_string(),
                shell_arguments: None,
                commands: vec![TerminalCommand {
                    command_type: TerminalCommandType::PowerShellFunction,
                    file_name: None,
                    arguments: None,
                    command: Some("Start-CrawlerDouyin".to_string()),
                }],
                environment_variables: Default::default(),
                enabled: true,
                order: 4,
                tags: Vec::new(),
            },
            WorkspaceDefinition {
                id: "waiting".to_string(),
                name: "等待中".to_string(),
                description: Some("备用占位 Tab（仅打开目录）".to_string()),
                working_directory: r"F:\tmp".to_string(),
                terminal_title: "等待中".to_string(),
                shell: "pwsh".to_string(),
                shell_arguments: None,
                commands: vec![TerminalCommand {
                    command_type: TerminalCommandType::None,
                    ..Default::default()
                }],
                environment_variables: Default::default(),
                enabled: true,
                order: 5,
                tags: Vec::new(),
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_catalog_matches_wpf() {
        let config = create_default();
        let ids: Vec<&str> = config.workspaces.iter().map(|w| w.id.as_str()).collect();
        assert_eq!(
            ids,
            vec!["workbuddy", "qoder", "zcode", "douyin-spider", "waiting"]
        );
        assert!(config.terminal.reuse_window);
        assert!(config.terminal.keep_open);
        assert_eq!(config.terminal.default_shell, "pwsh");
    }
}
