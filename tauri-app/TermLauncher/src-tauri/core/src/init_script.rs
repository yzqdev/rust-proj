//! Shell 初始化命令构造（pwsh / powershell / cmd）。
//!
//! 关键机制与 WPF 版完全一致：
//! - PowerShell 使用 UTF-16LE Base64 + `-EncodedCommand`，规避 PS → wt → pwsh 引号传递链截断；
//! - cmd 没有 EncodedCommand，用 `/k title … & 命令` 近似；
//! - 可执行文件 / 脚本一律使用调用运算符与单引号包裹路径，不做整条命令字符串拼接。

use crate::errors::AppError;
use crate::models::{TerminalCommand, TerminalCommandType, TerminalOptions};
use crate::terminal::TerminalTabSpec;
use base64::Engine;

/// 根据 Shell 构造“启动 Shell 自身”所需的参数（不含 wt 的 new-tab/--title/-d）。
pub fn build_shell_arguments(
    tab: &TerminalTabSpec,
    options: &TerminalOptions,
) -> Result<Vec<String>, AppError> {
    if powershell::handles(&tab.shell) {
        Ok(powershell::build(tab, options))
    } else if cmd::handles(&tab.shell) {
        cmd::build(tab, options)
    } else {
        Err(AppError::Launch(format!(
            "不支持的 Shell：{}（支持 pwsh / powershell / cmd）",
            tab.shell
        )))
    }
}

fn split_shell_arguments(arguments: Option<&str>) -> Vec<String> {
    arguments
        .unwrap_or_default()
        .split(' ')
        .filter(|part| !part.is_empty())
        .map(str::to_string)
        .collect()
}

pub mod powershell {
    use super::*;

    pub fn handles(shell: &str) -> bool {
        shell.eq_ignore_ascii_case("pwsh")
            || shell.eq_ignore_ascii_case("pwsh.exe")
            || shell.eq_ignore_ascii_case("powershell")
            || shell.eq_ignore_ascii_case("powershell.exe")
    }

    pub fn build(tab: &TerminalTabSpec, options: &TerminalOptions) -> Vec<String> {
        let mut args = vec![tab.shell.clone()];
        args.extend(split_shell_arguments(tab.shell_arguments.as_deref()));

        if options.keep_open {
            args.push("-NoExit".to_string());
        }

        args.push("-EncodedCommand".to_string());
        args.push(encode_init_script(&build_init_script(
            &tab.title,
            &tab.commands,
        )));
        args
    }

    /// 构造 Shell 初始化脚本：设置 WindowTitle，再顺序执行初始化命令。
    pub fn build_init_script(title: &str, commands: &[TerminalCommand]) -> String {
        let mut lines: Vec<String> = Vec::new();

        if !title.is_empty() {
            lines.push(format!(
                "$Host.UI.RawUI.WindowTitle={}",
                quote_double(title)
            ));
        }

        for command in commands {
            if let Some(line) = render_command(command) {
                lines.push(line);
            }
        }

        lines.join("; ")
    }

    /// 按命令类型渲染为 PowerShell 语句。Executable 与 Script 均用调用运算符执行——
    /// pwsh 对 bat/cmd 会自动经由 cmd 解释，路径含空格时由单引号保护。
    pub fn render_command(command: &TerminalCommand) -> Option<String> {
        match command.command_type {
            TerminalCommandType::None => None,
            TerminalCommandType::Executable | TerminalCommandType::Script => {
                let path = quote_single(command.file_name.as_deref().unwrap_or_default());
                Some(format!(
                    "& {}{}",
                    path,
                    append_arguments(command.arguments.as_deref())
                ))
            }
            TerminalCommandType::ShellCommand | TerminalCommandType::PowerShellFunction => {
                command.command.clone()
            }
        }
    }

    /// UTF-16LE Base64 编码（等价原脚本的 `[Text.Encoding]::Unicode`）。
    pub fn encode_init_script(script: &str) -> String {
        let mut bytes = Vec::with_capacity(script.len() * 2);
        for unit in script.encode_utf16() {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        base64::engine::general_purpose::STANDARD.encode(bytes)
    }

    pub fn quote_single(text: &str) -> String {
        format!("'{}'", text.replace('\'', "''"))
    }

    pub fn quote_double(text: &str) -> String {
        format!("\"{}\"", text.replace('`', "``").replace('"', "`\""))
    }

    fn append_arguments(arguments: Option<&str>) -> String {
        match arguments {
            Some(value) if !value.trim().is_empty() => format!(" {value}"),
            _ => String::new(),
        }
    }
}

pub mod cmd {
    use super::*;

    pub fn handles(shell: &str) -> bool {
        shell.eq_ignore_ascii_case("cmd") || shell.eq_ignore_ascii_case("cmd.exe")
    }

    pub fn build(
        tab: &TerminalTabSpec,
        options: &TerminalOptions,
    ) -> Result<Vec<String>, AppError> {
        let mut args = vec![tab.shell.clone()];
        args.extend(split_shell_arguments(tab.shell_arguments.as_deref()));
        args.push(if options.keep_open { "/k" } else { "/c" }.to_string());
        args.push(build_init_string(&tab.title, &tab.commands)?);
        Ok(args)
    }

    pub fn build_init_string(
        title: &str,
        commands: &[TerminalCommand],
    ) -> Result<String, AppError> {
        let mut parts: Vec<String> = Vec::new();

        if !title.is_empty() {
            parts.push(format!("title {title}"));
        }

        for command in commands {
            if let Some(line) = render_command(command)? {
                parts.push(line);
            }
        }

        Ok(parts.join(" & "))
    }

    pub fn render_command(command: &TerminalCommand) -> Result<Option<String>, AppError> {
        match command.command_type {
            TerminalCommandType::None => Ok(None),
            TerminalCommandType::Executable | TerminalCommandType::Script => {
                let quoted = quote(command.file_name.as_deref().unwrap_or_default())?;
                Ok(Some(format!(
                    "{}{}",
                    quoted,
                    append_arguments(command.arguments.as_deref())
                )))
            }
            TerminalCommandType::ShellCommand | TerminalCommandType::PowerShellFunction => {
                Ok(command.command.clone())
            }
        }
    }

    /// cmd 仅支持双引号包裹路径；引号嵌套无法转义，含引号的值应改用 pwsh。
    pub fn quote(text: &str) -> Result<String, AppError> {
        if text.contains('"') {
            return Err(AppError::Launch(format!(
                "cmd Shell 不支持包含双引号的路径或命令：{text}"
            )));
        }
        Ok(format!("\"{text}\""))
    }

    fn append_arguments(arguments: Option<&str>) -> String {
        match arguments {
            Some(value) if !value.trim().is_empty() => format!(" {value}"),
            _ => String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::TerminalCommandType;

    fn command(
        command_type: TerminalCommandType,
        file_name: Option<&str>,
        arguments: Option<&str>,
        command: Option<&str>,
    ) -> TerminalCommand {
        TerminalCommand {
            command_type,
            file_name: file_name.map(str::to_string),
            arguments: arguments.map(str::to_string),
            command: command.map(str::to_string),
        }
    }

    fn tab(
        shell: &str,
        shell_arguments: Option<&str>,
        commands: Vec<TerminalCommand>,
    ) -> TerminalTabSpec {
        TerminalTabSpec {
            title: "t".to_string(),
            working_directory: r"C:\dir with space".to_string(),
            shell: shell.to_string(),
            shell_arguments: shell_arguments.map(str::to_string),
            commands,
        }
    }

    #[test]
    fn encoded_command_round_trips_as_utf16le() {
        let script = powershell::build_init_script(
            "workbuddy",
            &[command(
                TerminalCommandType::Executable,
                Some(r".\wb2api.exe"),
                None,
                None,
            )],
        );
        let encoded = powershell::encode_init_script(&script);
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .expect("base64");
        let decoded = String::from_utf16(
            &bytes
                .chunks(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .collect::<Vec<_>>(),
        )
        .expect("utf16");

        assert_eq!(script, decoded);
        assert!(decoded.contains("$Host.UI.RawUI.WindowTitle=\"workbuddy\""));
        assert!(decoded.contains("& '.\\wb2api.exe'"));
    }

    #[test]
    fn chinese_title_preserved() {
        let script = powershell::build_init_script(
            "抖音爬虫",
            &[command(
                TerminalCommandType::PowerShellFunction,
                None,
                None,
                Some("Start-CrawlerDouyin"),
            )],
        );
        assert!(script.contains("$Host.UI.RawUI.WindowTitle=\"抖音爬虫\""));
        assert!(script.contains("Start-CrawlerDouyin"));
    }

    #[test]
    fn title_quotes_are_escaped() {
        let script = powershell::build_init_script("a\"b", &[]);
        assert_eq!(script, "$Host.UI.RawUI.WindowTitle=\"a`\"b\"");
    }

    #[test]
    fn script_file_uses_call_operator() {
        let script = powershell::build_init_script(
            "qoder",
            &[command(
                TerminalCommandType::Script,
                Some(r".\start-qoder-proxy.bat"),
                None,
                None,
            )],
        );
        assert!(script.contains("& '.\\start-qoder-proxy.bat'"));
    }

    #[test]
    fn executable_arguments_appended() {
        let script = powershell::build_init_script(
            "t",
            &[command(
                TerminalCommandType::Executable,
                Some("app.exe"),
                Some("--port 8080"),
                None,
            )],
        );
        assert!(script.contains("& 'app.exe' --port 8080"));
    }

    #[test]
    fn none_command_produces_title_only() {
        let script = powershell::build_init_script(
            "等待中",
            &[command(TerminalCommandType::None, None, None, None)],
        );
        assert_eq!(script, "$Host.UI.RawUI.WindowTitle=\"等待中\"");
    }

    #[test]
    fn powershell_args_include_no_exit_and_encoded_command() {
        let args = powershell::build(
            &tab(
                "pwsh",
                None,
                vec![command(
                    TerminalCommandType::ShellCommand,
                    None,
                    None,
                    Some("npm run dev"),
                )],
            ),
            &TerminalOptions {
                keep_open: true,
                ..TerminalOptions::default()
            },
        );

        assert_eq!(args[0], "pwsh");
        assert!(args.contains(&"-NoExit".to_string()));
        let index = args.iter().position(|a| a == "-EncodedCommand").unwrap();
        assert_eq!(index + 1, args.len() - 1);
        assert!(!args.last().unwrap().is_empty());
    }

    #[test]
    fn shell_arguments_are_passed_through() {
        let args = powershell::build(
            &tab("pwsh", Some("-NoProfile"), vec![]),
            &TerminalOptions::default(),
        );
        assert!(args.contains(&"-NoProfile".to_string()));
    }

    #[test]
    fn cmd_builds_title_and_quoted_path() {
        let args = cmd::build(
            &TerminalTabSpec {
                title: "tools".to_string(),
                working_directory: r"C:\My Tools".to_string(),
                shell: "cmd".to_string(),
                shell_arguments: None,
                commands: vec![command(
                    TerminalCommandType::Script,
                    Some(r"tools\run.bat"),
                    Some("arg1"),
                    None,
                )],
            },
            &TerminalOptions {
                keep_open: true,
                ..TerminalOptions::default()
            },
        )
        .expect("cmd args");

        assert_eq!(args[0], "cmd");
        assert_eq!(args[1], "/k");
        assert!(args[2].contains(r#"title tools & "tools\run.bat" arg1"#));
    }

    #[test]
    fn cmd_quote_with_double_quote_fails() {
        let error = cmd::quote("C:\\a\"b\\run.bat").unwrap_err();
        assert!(error.to_string().contains("双引号"));
    }
}
