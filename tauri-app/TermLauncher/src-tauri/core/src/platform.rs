//! 平台相关定位：Shell 可执行文件与 Windows Terminal（wt.exe）。
//! 逻辑与 WPF 版 `ShellLocator` / `WindowsTerminalLocator` 对齐。

use std::path::{Path, PathBuf};

/// Shell 定位抽象，便于在测试中替换。
pub trait ShellLocator: Send + Sync {
    /// 返回 Shell 可执行文件；找不到返回 None。
    fn resolve(&self, shell_name: &str) -> Option<PathBuf>;
}

/// 系统 Shell 定位：pwsh → %ProgramFiles%\PowerShell\7 与 PATH；
/// powershell → 系统目录；cmd → %ComSpec%。
#[derive(Debug, Default)]
pub struct SystemShellLocator;

impl ShellLocator for SystemShellLocator {
    fn resolve(&self, shell_name: &str) -> Option<PathBuf> {
        if shell_name.trim().is_empty() {
            return None;
        }

        let name = Path::new(shell_name.trim())
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(shell_name.trim())
            .to_string();

        if name.eq_ignore_ascii_case("pwsh") || name.eq_ignore_ascii_case("pwsh.exe") {
            if let Some(program_files) = env_dir("ProgramFiles", "ProgramW6432") {
                let candidate = program_files.join("PowerShell").join("7").join("pwsh.exe");
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
            return search_path("pwsh.exe");
        }

        if name.eq_ignore_ascii_case("powershell") || name.eq_ignore_ascii_case("powershell.exe") {
            if let Some(windows) = env_dir("WINDIR", "SystemRoot") {
                let candidate = windows
                    .join("System32")
                    .join("WindowsPowerShell")
                    .join("v1.0")
                    .join("powershell.exe");
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
            return search_path("powershell.exe");
        }

        if name.eq_ignore_ascii_case("cmd") || name.eq_ignore_ascii_case("cmd.exe") {
            if let Ok(comspec) = std::env::var("ComSpec") {
                let path = PathBuf::from(comspec);
                if path.is_file() {
                    return Some(path);
                }
            }
            return search_path("cmd.exe");
        }

        search_path(&name)
    }
}

fn env_dir(primary: &str, fallback: &str) -> Option<PathBuf> {
    std::env::var(primary)
        .ok()
        .filter(|v| !v.trim().is_empty())
        .or_else(|| {
            std::env::var(fallback)
                .ok()
                .filter(|v| !v.trim().is_empty())
        })
        .map(PathBuf::from)
}

/// 在 PATH 中查找文件。
pub fn search_path(file_name: &str) -> Option<PathBuf> {
    let path_env = std::env::var("PATH").ok()?;
    for dir in std::env::split_paths(&path_env) {
        let candidate = dir.join(file_name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// 定位 wt.exe：显式配置 → %LOCALAPPDATA%\Microsoft\WindowsApps → PATH。
///
/// 若显式配置为绝对路径但文件不存在，直接失败（不静默回退），与 WPF 版一致。
pub fn locate_windows_terminal(configured: Option<&str>) -> Option<PathBuf> {
    if let Some(configured) = configured.map(str::trim).filter(|v| !v.is_empty()) {
        let path = PathBuf::from(configured);
        if path.is_absolute() {
            return path.is_file().then_some(path);
        }

        if let Some(found) = search_path(configured) {
            return Some(found);
        }
    }

    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        let candidate = Path::new(&local_app_data)
            .join("Microsoft")
            .join("WindowsApps")
            .join("wt.exe");
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    search_path("wt.exe")
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeLocator(Option<PathBuf>);

    impl ShellLocator for FakeLocator {
        fn resolve(&self, _shell_name: &str) -> Option<PathBuf> {
            self.0.clone()
        }
    }

    #[test]
    fn fake_locator_is_usable_for_tests() {
        let locator = FakeLocator(Some(PathBuf::from(r"C:\pwsh.exe")));
        assert!(locator.resolve("pwsh").is_some());
    }

    #[test]
    fn absolute_missing_wt_returns_none() {
        assert!(locate_windows_terminal(Some(r"Z:\no\such\wt.exe")).is_none());
    }

    #[test]
    fn empty_shell_name_returns_none() {
        assert!(SystemShellLocator.resolve("  ").is_none());
    }
}
