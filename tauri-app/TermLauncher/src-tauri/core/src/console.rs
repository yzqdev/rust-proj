//! 可选的调试控制台窗口。
//!
//! 应用以 `windows_subsystem = "windows"` 启动（无控制台）。开启“显示控制台”后，
//! 通过 Win32 `AllocConsole` 创建控制台，并把与文件日志相同的行写入其中（`WriteConsoleW`，
//! 直接使用 UTF-16，中文无需额外代码页设置）。
//!
//! 仅当控制台由本程序分配时才在关闭时 `FreeConsole`，避免影响外部终端。

use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Default)]
pub struct ConsoleOutput {
    enabled: AtomicBool,
    owned: AtomicBool,
}

impl ConsoleOutput {
    pub fn new() -> Self {
        Self::default()
    }

    /// 显示或隐藏控制台。重复调用幂等。
    pub fn set_visible(&self, visible: bool) {
        imp::set_visible(self, visible);
    }

    /// 写入一行文本（自动追加 CRLF）。未启用时为空操作。
    pub fn write_line(&self, line: &str) {
        if !self.enabled.load(Ordering::SeqCst) {
            return;
        }

        imp::write_line(self, line);
    }
}

#[cfg(windows)]
mod imp {
    use super::ConsoleOutput;
    use std::sync::atomic::Ordering;
    use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
    use windows_sys::Win32::System::Console::{
        AllocConsole, FreeConsole, GetConsoleWindow, GetStdHandle, STD_OUTPUT_HANDLE,
        SetConsoleTitleW, WriteConsoleW,
    };

    pub fn set_visible(console: &ConsoleOutput, visible: bool) {
        if visible {
            if console.enabled.load(Ordering::SeqCst) {
                return;
            }

            let mut owned = false;
            if unsafe { GetConsoleWindow() }.is_null() {
                if unsafe { AllocConsole() } == 0 {
                    return;
                }

                owned = true;
                let title: Vec<u16> = "TermLauncher 控制台\0".encode_utf16().collect();
                unsafe {
                    SetConsoleTitleW(title.as_ptr());
                }
            }

            console.owned.store(owned, Ordering::SeqCst);
            console.enabled.store(true, Ordering::SeqCst);
        } else {
            console.enabled.store(false, Ordering::SeqCst);

            if console.owned.swap(false, Ordering::SeqCst) {
                unsafe {
                    FreeConsole();
                }
            }
        }
    }

    pub fn write_line(console: &ConsoleOutput, line: &str) {
        // 用户可能在外部关闭控制台窗口，此时停止写入并复位状态。
        if unsafe { GetConsoleWindow() }.is_null() {
            console.enabled.store(false, Ordering::SeqCst);
            console.owned.store(false, Ordering::SeqCst);
            return;
        }

        let handle = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) };
        if handle.is_null() || handle == INVALID_HANDLE_VALUE {
            return;
        }

        let mut text: Vec<u16> = line.encode_utf16().collect();
        text.push(b'\r' as u16);
        text.push(b'\n' as u16);

        let mut written = 0u32;
        unsafe {
            WriteConsoleW(
                handle,
                text.as_ptr(),
                text.len() as u32,
                &mut written,
                std::ptr::null(),
            );
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::ConsoleOutput;

    pub fn set_visible(console: &ConsoleOutput, _visible: bool) {
        // 非 Windows 平台不提供控制台分配能力；保持关闭状态。
        console
            .enabled
            .store(false, std::sync::atomic::Ordering::SeqCst);
    }

    pub fn write_line(_console: &ConsoleOutput, _line: &str) {}
}
