//! Windows 系统能力：全局热键、自启动注册表、鼠标角触发。
//! 非 Windows 平台提供空实现，保证编译通过。

#[cfg(windows)]
mod imp {
    use std::sync::mpsc::Sender;
    use windows::Win32::Foundation::{LPARAM, POINT, WPARAM};
    use windows::Win32::System::Threading::GetCurrentThreadId;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
        MOD_SHIFT,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, GetCursorPos, GetMessageW, GetSystemMetrics, PostThreadMessageW,
        TranslateMessage, MSG, SM_CXSCREEN, SM_CYSCREEN, WM_HOTKEY,
    };

    const HOTKEY_ID: i32 = 1;
    const WM_QUIT_THREAD: u32 = 0x8002; // WM_APP + 2，不能用 0x0012（那是 WM_QUIT，会关闭整个应用）

    pub fn mods_from_i32(v: i32) -> u32 {
        let mut m = MOD_NOREPEAT.0;
        if v & 1 != 0 { m |= MOD_ALT.0; }
        if v & 2 != 0 { m |= MOD_CONTROL.0; }
        if v & 4 != 0 { m |= MOD_SHIFT.0; }
        m
    }

    pub fn start_hotkey_listener(mods: i32, key: i32, tx: Sender<()>) -> Result<u32, String> {
        let tid = unsafe { GetCurrentThreadId() };
        std::thread::spawn(move || {
            let m = mods_from_i32(mods);
            let fm = HOT_KEY_MODIFIERS(m);
            let registered = unsafe { RegisterHotKey(None, HOTKEY_ID, fm, key as u32) }.is_ok();
            let fallback = if !registered {
                unsafe { RegisterHotKey(None, HOTKEY_ID, HOT_KEY_MODIFIERS(m | MOD_SHIFT.0), key as u32) }.is_ok()
            } else { false };
            if !registered && !fallback { return; }
            let mut msg = MSG::default();
            loop {
                let ret = unsafe { GetMessageW(&mut msg, None, 0, 0) };
                if !ret.as_bool() { break; }
                if msg.message == WM_HOTKEY && msg.wParam == WPARAM(HOTKEY_ID as usize) {
                    let _ = tx.send(());
                }
                if msg.message == WM_QUIT_THREAD { break; }
                unsafe { let _ = TranslateMessage(&msg); DispatchMessageW(&msg); }
            }
            let _ = unsafe { UnregisterHotKey(None, HOTKEY_ID) };
        });
        Ok(tid)
    }

    pub fn stop_hotkey_listener(tid: u32) {
        unsafe { let _ = PostThreadMessageW(tid, WM_QUIT_THREAD, WPARAM(0), LPARAM(0)); }
    }

    pub fn set_autostart(enabled: bool, exe_path: &str) -> Result<(), String> {
        use windows::Win32::System::Registry::{
            RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
            KEY_READ, KEY_WRITE, REG_SZ,
        };
        use windows::core::w;
        let path = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
        let name = w!("QuickNote");
        unsafe {
            let mut hkey = HKEY::default();
            RegOpenKeyExW(HKEY_CURRENT_USER, path, Some(0), KEY_READ | KEY_WRITE, &mut hkey)
                .ok().map_err(|e| e.code().to_string())?;
            if enabled {
                let bytes: &[u8] = std::slice::from_raw_parts(
                    exe_path.as_ptr(),
                    exe_path.len() * std::mem::size_of::<u16>(),
                );
                RegSetValueExW(hkey, name, Some(0), REG_SZ, Some(bytes))
                    .ok().map_err(|e| e.code().to_string())?;
            } else {
                let _ = RegDeleteValueW(hkey, name);
            }
            let _ = RegCloseKey(hkey);
        }
        Ok(())
    }

    pub fn cursor_position() -> (i32, i32) {
        let mut p = POINT::default();
        unsafe { let _ = GetCursorPos(&mut p); }
        (p.x, p.y)
    }

    pub fn screen_size() -> (i32, i32) {
        unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) }
    }
}

#[cfg(not(windows))]
mod imp {
    use std::sync::mpsc::Sender;
    pub fn mods_from_i32(_: i32) -> u32 { 0 }
    pub fn start_hotkey_listener(_: i32, _: i32, _: Sender<()>) -> Result<u32, String> { Err("仅 Windows 支持".into()) }
    pub fn stop_hotkey_listener(_: u32) {}
    pub fn set_autostart(_: bool, _: &str) -> Result<(), String> { Err("仅 Windows 支持".into()) }
    pub fn cursor_position() -> (i32, i32) { (0, 0) }
    pub fn screen_size() -> (i32, i32) { (0, 0) }
}

pub use imp::*;

/// 鼠标角命中判定：position 取 "左上"/"右上"/"左下"/"右下"。
pub fn in_corner(position: &str, sensitivity: i32, margin: i32) -> bool {
    let (x, y) = cursor_position();
    let (w, h) = screen_size();
    let s = sensitivity.clamp(4, 40);
    let m = margin.max(0);
    match position {
        "左上" => x < s + m && y < s + m,
        "右上" => x > w - s - m && y < s + m,
        "左下" => x < s + m && y > h - s - m,
        "右下" => x > w - s - m && y > h - s - m,
        _ => false,
    }
}
