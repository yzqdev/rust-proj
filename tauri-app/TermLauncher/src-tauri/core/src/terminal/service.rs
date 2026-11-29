//! wt.exe 启动：定位 → 构造参数 → 启动进程并等待退出（最多 10 秒）。
//! 进程以参数数组启动，不经过 shell 字符串拼接。

use crate::errors::AppError;
use crate::logging::Logger;
use crate::models::TerminalOptions;
use crate::platform::locate_windows_terminal;
use crate::terminal::args::build_wt_arguments;
use crate::terminal::{TerminalAvailability, TerminalLaunchResult, TerminalTabSpec};
use std::sync::Arc;
use std::time::{Duration, Instant};

const WAIT_TIMEOUT: Duration = Duration::from_millis(10_000);
const POLL_INTERVAL: Duration = Duration::from_millis(50);

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// 可替换的启动器抽象，便于单元测试注入假实现。
pub trait TerminalLauncher: Send + Sync {
    fn launch(&self, tabs: &[TerminalTabSpec], options: &TerminalOptions) -> TerminalLaunchResult;

    fn check_availability(&self, executable_override: Option<&str>) -> TerminalAvailability;
}

/// IWindowsTerminalService 的默认实现。
pub struct WindowsTerminalService {
    logger: Arc<Logger>,
}

impl WindowsTerminalService {
    pub fn new(logger: Arc<Logger>) -> Self {
        Self { logger }
    }
}

impl TerminalLauncher for WindowsTerminalService {
    fn check_availability(&self, executable_override: Option<&str>) -> TerminalAvailability {
        match locate_windows_terminal(executable_override) {
            Some(path) => TerminalAvailability {
                is_available: true,
                executable_path: Some(path.display().to_string()),
                reason: None,
            },
            None => TerminalAvailability {
                is_available: false,
                executable_path: None,
                reason: Some(
                    "未找到 wt.exe。可在设置中指定完整路径，或安装 Windows Terminal。".to_string(),
                ),
            },
        }
    }

    fn launch(&self, tabs: &[TerminalTabSpec], options: &TerminalOptions) -> TerminalLaunchResult {
        let Some(executable) = locate_windows_terminal(Some(&options.executable)) else {
            return TerminalLaunchResult::failure(format!(
                "未找到 Windows Terminal（wt.exe）。配置值：{}。可在设置中指定完整路径或安装 Windows Terminal。",
                options.executable
            ));
        };

        let arguments = match build_wt_arguments(tabs, options) {
            Ok(arguments) => arguments,
            Err(error) => return TerminalLaunchResult::failure(error.to_string()),
        };

        self.logger.info(
            "WindowsTerminalService",
            format!(
                "启动 Windows Terminal：{} {}",
                executable.display(),
                arguments.join(" ")
            ),
        );

        let mut command = std::process::Command::new(&executable);
        command.args(&arguments);

        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(CREATE_NO_WINDOW);
        }

        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(error) => {
                self.logger.error(
                    "WindowsTerminalService",
                    format!("启动进程失败 {}：{}", executable.display(), error),
                );
                return TerminalLaunchResult {
                    success: false,
                    executable_path: Some(executable.display().to_string()),
                    process_id: None,
                    exit_code: None,
                    error: Some(format!("启动失败：{error}")),
                    arguments,
                };
            }
        };

        let process_id = child.id();
        let deadline = Instant::now() + WAIT_TIMEOUT;

        loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    let exit_code = status.code();
                    if status.success() {
                        self.logger.info(
                            "WindowsTerminalService",
                            format!("Windows Terminal 已退出，ExitCode={exit_code:?}"),
                        );
                        return TerminalLaunchResult {
                            success: true,
                            executable_path: Some(executable.display().to_string()),
                            process_id: Some(process_id),
                            exit_code,
                            error: None,
                            arguments,
                        };
                    }

                    let message = format!(
                        "进程退出码非 0（{}）：{}",
                        exit_code.unwrap_or(-1),
                        executable.display()
                    );
                    self.logger.error("WindowsTerminalService", &message);
                    return TerminalLaunchResult {
                        success: false,
                        executable_path: Some(executable.display().to_string()),
                        process_id: Some(process_id),
                        exit_code,
                        error: Some(message),
                        arguments,
                    };
                }
                Ok(None) => {
                    if Instant::now() >= deadline {
                        let message = format!(
                            "进程未在 {}ms 内退出：{}（进程仍在运行，PID {process_id}）",
                            WAIT_TIMEOUT.as_millis(),
                            executable.display()
                        );
                        self.logger.warn("WindowsTerminalService", &message);
                        return TerminalLaunchResult {
                            success: false,
                            executable_path: Some(executable.display().to_string()),
                            process_id: Some(process_id),
                            exit_code: None,
                            error: Some(message),
                            arguments,
                        };
                    }
                    std::thread::sleep(POLL_INTERVAL);
                }
                Err(error) => {
                    let message = format!("启动失败：{error}");
                    self.logger.error("WindowsTerminalService", &message);
                    return TerminalLaunchResult {
                        success: false,
                        executable_path: Some(executable.display().to_string()),
                        process_id: Some(process_id),
                        exit_code: None,
                        error: Some(message),
                        arguments,
                    };
                }
            }
        }
    }
}

/// 打开目录（等价 WPF 版 `Process.Start(UseShellExecute=true)`）。
pub fn open_directory(path: &str) -> Result<(), AppError> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidArgument("目录不存在：".to_string()));
    }

    let directory = std::path::Path::new(trimmed);
    if !directory.is_dir() {
        return Err(AppError::InvalidArgument(format!("目录不存在：{trimmed}")));
    }

    #[cfg(windows)]
    {
        std::process::Command::new("explorer.exe")
            .arg(directory)
            .spawn()
            .map_err(|error| AppError::Io(format!("打开目录失败：{error}")))?;
        Ok(())
    }

    #[cfg(not(windows))]
    {
        Err(AppError::InvalidArgument(
            "仅支持在 Windows 上打开文件夹。".to_string(),
        ))
    }
}
