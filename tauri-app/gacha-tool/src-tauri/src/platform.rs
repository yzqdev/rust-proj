//! platform.rs —— 对应 Go system.go。
//! 开机启动（写注册表 Run 键，与 Electron app.setLoginItemSettings 行为一致）。

/// 当前可执行文件路径
pub fn os_executable() -> String {
    std::env::current_exe()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// 开机启动：写注册表 HKCU Run 键（值名 GachaTool，与 Go/Electron 版一致）
#[cfg(windows)]
pub fn set_start_on_login(enabled: bool) {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_SET_VALUE};
    let hkcu = winreg::RegKey::predef(HKEY_CURRENT_USER);
    let run_key = r"Software\Microsoft\Windows\CurrentVersion\Run";
    let Ok(key) = hkcu.open_subkey_with_flags(run_key, KEY_SET_VALUE) else {
        return;
    };
    if enabled {
        let _ = key.set_value("GachaTool", &os_executable());
    } else {
        let _ = key.delete_value("GachaTool");
    }
}

#[cfg(not(windows))]
pub fn set_start_on_login(_enabled: bool) {}
