//! Windows Terminal 命令行参数构造：
//! `wt [-w 0] new-tab --title T -d D shell ... ; new-tab ... `
//! 所有参数以参数数组形式生成，不做整条命令字符串拼接。

use crate::errors::AppError;
use crate::init_script::build_shell_arguments;
use crate::models::TerminalOptions;
use crate::terminal::TerminalTabSpec;

pub fn build_wt_arguments(
    tabs: &[TerminalTabSpec],
    options: &TerminalOptions,
) -> Result<Vec<String>, AppError> {
    let mut args: Vec<String> = Vec::new();

    if options.reuse_window {
        args.push("-w".to_string());
        args.push("0".to_string());
    }

    for (index, tab) in tabs.iter().enumerate() {
        if index > 0 {
            args.push(";".to_string());
        }

        args.push("new-tab".to_string());
        args.push("--title".to_string());
        args.push(tab.title.clone());
        args.push("-d".to_string());
        args.push(tab.working_directory.clone());
        args.extend(build_shell_arguments(tab, options)?);
    }

    Ok(args)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::defaults;
    use crate::models::TerminalCommandType;

    fn spec(title: &str, dir: &str, shell: &str) -> TerminalTabSpec {
        TerminalTabSpec {
            title: title.to_string(),
            working_directory: dir.to_string(),
            shell: shell.to_string(),
            shell_arguments: None,
            commands: Vec::new(),
        }
    }

    #[test]
    fn default_five_tabs_matches_original_structure() {
        let config = defaults::create_default();
        let tabs: Vec<TerminalTabSpec> = config
            .workspaces
            .iter()
            .map(|w| TerminalTabSpec {
                title: w.terminal_title.clone(),
                working_directory: w.working_directory.clone(),
                shell: w.shell.clone(),
                shell_arguments: w.shell_arguments.clone(),
                commands: w.commands.clone(),
            })
            .collect();

        let args = build_wt_arguments(&tabs, &config.terminal).expect("args");

        assert_eq!(args[0], "-w");
        assert_eq!(args[1], "0");
        assert_eq!(args[2], "new-tab");
        assert_eq!(args[3], "--title");
        assert_eq!(args[4], "workbuddy");
        assert_eq!(args[5], "-d");
        assert_eq!(args[6], config.workspaces[0].working_directory);
        assert_eq!(args.iter().filter(|a| *a == ";").count(), 4);
        assert_eq!(args.iter().filter(|a| *a == "new-tab").count(), 5);
        assert_eq!(args.iter().filter(|a| *a == "-EncodedCommand").count(), 5);
    }

    #[test]
    fn directory_with_spaces_is_single_argument() {
        let args = build_wt_arguments(
            &[spec("t", r"C:\Program Files\Test Dir", "pwsh")],
            &TerminalOptions::default(),
        )
        .unwrap();
        assert!(args.contains(&r"C:\Program Files\Test Dir".to_string()));
    }

    #[test]
    fn reuse_window_false_omits_selector() {
        let args = build_wt_arguments(
            &[spec("t", r"C:\d", "pwsh")],
            &TerminalOptions {
                reuse_window: false,
                ..TerminalOptions::default()
            },
        )
        .unwrap();
        assert_eq!(args[0], "new-tab");
        assert!(!args.contains(&"-w".to_string()));
    }

    #[test]
    fn keep_open_false_omits_no_exit() {
        let args = build_wt_arguments(
            &[spec("t", r"C:\d", "pwsh")],
            &TerminalOptions {
                keep_open: false,
                ..TerminalOptions::default()
            },
        )
        .unwrap();
        assert!(!args.contains(&"-NoExit".to_string()));
    }

    #[test]
    fn cmd_shell_uses_slash_k() {
        let args =
            build_wt_arguments(&[spec("t", r"C:\d", "cmd")], &TerminalOptions::default()).unwrap();
        assert!(args.contains(&"/k".to_string()));
    }

    #[test]
    fn unsupported_shell_returns_error() {
        let error = build_wt_arguments(&[spec("t", r"C:\d", "fish")], &TerminalOptions::default())
            .unwrap_err();
        assert!(error.to_string().contains("不支持的 Shell"));
    }

    #[test]
    fn executable_command_encoded_in_tab() {
        let tab = TerminalTabSpec {
            title: "zcode".to_string(),
            working_directory: r"F:\dist".to_string(),
            shell: "pwsh".to_string(),
            shell_arguments: None,
            commands: vec![crate::models::TerminalCommand {
                command_type: TerminalCommandType::Executable,
                file_name: Some(r".\zcode-proxy-multi.exe".to_string()),
                arguments: None,
                command: None,
            }],
        };

        let args = build_wt_arguments(&[tab], &TerminalOptions::default()).unwrap();
        let encoded = args
            .iter()
            .position(|a| a == "-EncodedCommand")
            .map(|i| args[i + 1].clone())
            .expect("encoded");

        use base64::Engine;
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .unwrap();
        let decoded = String::from_utf16(
            &bytes
                .chunks(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .collect::<Vec<_>>(),
        )
        .unwrap();

        assert!(decoded.contains("$Host.UI.RawUI.WindowTitle=\"zcode\""));
        assert!(decoded.contains(r"& '.\zcode-proxy-multi.exe'"));
    }
}
