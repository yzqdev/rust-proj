# Windows API 集成代码

## 一、依赖组织

只把 Windows 依赖放进目标条件段，避免 macOS/Linux 构建拉取无关 crate：

```toml
[target.'cfg(windows)'.dependencies]
windows = { version = "0.58", features = [
    "Win32_Foundation",
    "Win32_System_Power",
    "Win32_System_SystemInformation",
    "Win32_UI_WindowsAndMessaging",
    "Win32_UI_Shell",
] }
winreg = "0.52"
```

> 版本号仅示意。`windows` crate 的版本与 feature 名称、`winreg` 的 API 会随版本变化，实际以 `cargo add windows --features ...`、`cargo add winreg` 解析到的当前稳定版本为准，并对照 docs.rs 确认方法签名。

```rust
#[cfg(target_os = "windows")]
mod windows_impl;

#[tauri::command]
pub async fn keep_awake(enable: bool) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        return windows_impl::keep_awake(enable);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = enable;
        Err("当前平台不支持".into())
    }
}
```

## 二、电源管理：阻止休眠

```rust
// src/windows_impl.rs
use windows::Win32::System::Power::{
    SetThreadExecutionState, ES_CONTINUOUS, ES_SYSTEM_REQUIRED, EXECUTION_STATE,
};

pub fn keep_awake(enable: bool) -> Result<(), String> {
    let flags: EXECUTION_STATE = if enable {
        ES_CONTINUOUS | ES_SYSTEM_REQUIRED
    } else {
        ES_CONTINUOUS
    };

    let previous = unsafe { SetThreadExecutionState(flags) };
    if previous == EXECUTION_STATE(0) {
        return Err("SetThreadExecutionState 调用失败".into());
    }
    Ok(())
}
```

要点：

- 该 API 是线程级的；应在应用的长期存活线程或专门线程上调用。
- 任务结束或应用退出时恢复默认状态。
- 不要无条件常驻，耗电且影响用户体验。

## 三、系统信息

```rust
use sysinfo::System;

#[tauri::command]
pub fn system_snapshot() -> serde_json::Value {
    let mut sys = System::new_all();
    sys.refresh_all();

    serde_json::json!({
        "os": System::name(),
        "osVersion": System::os_version(),
        "kernel": System::kernel_version(),
        "host": System::host_name(),
        "totalMemory": sys.total_memory(),
        "usedMemory": sys.used_memory(),
        "cpuCount": sys.cpus().len(),
    })
}
```

需要 Win32 专属指标时再用 `windows` crate，例如屏幕尺寸：

```rust
#[cfg(target_os = "windows")]
pub fn primary_screen_size() -> (i32, i32) {
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};
    unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) }
}
```

注意：`GetSystemMetrics` 返回物理像素，且不考虑 DPI 缩放；界面尺寸仍应使用 Tauri 的逻辑像素 API。

## 四、注册表读写（用户级）

```rust
#[cfg(target_os = "windows")]
pub mod registry {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
    use winreg::RegKey;

    const SUBKEY: &str = r"Software\MyCompany\MyApp";

    pub fn write_string(name: &str, value: &str) -> std::io::Result<()> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let (key, _) = hkcu.create_subkey(SUBKEY)?;
        key.set_value(name, &value)?;
        Ok(())
    }

    pub fn read_string(name: &str) -> std::io::Result<Option<String>> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let key = hkcu.open_subkey_with_flags(SUBKEY, KEY_READ | KEY_WRITE)?;
        match key.get_value::<String, _>(name) {
            Ok(value) => Ok(Some(value)),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(err),
        }
    }
}
```

原则：

- 优先 `HKCU`，不需要管理员权限。
- 键名带公司/应用前缀，避免冲突。
- 读取失败返回 `None` 或默认值。
- 修改注册表前向用户说明，测试环境使用可删除的键。

## 五、文件关联（用户级）

用户级关联写在 `HKCU\Software\Classes`，不需要管理员权限，也不影响其他用户：

```text
HKCU\Software\Classes\MyApp.Document
    (Default) = "MyApp Document"
    shell\open\command
        (Default) = "\"C:\Path\MyApp.exe\" \"%1\""

HKCU\Software\Classes\.mydoc
    (Default) = "MyApp.Document"
```

```rust
#[cfg(target_os = "windows")]
pub fn register_file_association(exe: &std::path::Path, ext: &str) -> std::io::Result<()> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let classes = hkcu.open_subkey_with_flags(r"Software\Classes", winreg::enums::KEY_ALL_ACCESS)?;

    let prog_id = "MyApp.Document";
    let (prog, _) = classes.create_subkey(prog_id)?;
    prog.set_value("", &"MyApp Document")?;
    let (command, _) = prog.create_subkey(r"shell\open\command")?;
    command.set_value("", &format!("\"{}\" \"%1\"", exe.display()))?;

    let (assoc, _) = classes.create_subkey(ext)?;
    assoc.set_value("", &prog_id)?;
    Ok(())
}
```

更推荐使用安装器配置：

```json
{
  "bundle": {
    "fileAssociations": [
      { "ext": ["mydoc"], "name": "MyApp Document", "role": "Editor" }
    ]
  }
}
```

动态注册的代码必须提供对应的注销逻辑，并在卸载时清理。

## 六、默认程序打开文件/URL

不要执行 `start`、`explorer` 等 shell 命令。使用官方 opener 插件：

```rust
tauri::Builder::default().plugin(tauri_plugin_opener::init())
```

```ts
import { openUrl, openPath } from "@tauri-apps/plugin-opener";

await openUrl("https://tauri.app");
await openPath("C:/Users/me/Documents/report.pdf");
```

Rust 侧也可以调用 `tauri_plugin_opener::OpenerExt::opener()`（API 以插件版本为准）。

## 七、通知

简单场景使用官方插件：

```ts
import { isPermissionGranted, requestPermission, sendNotification } from "@tauri-apps/plugin-notification";

let granted = await isPermissionGranted();
if (!granted) granted = (await requestPermission()) === "granted";
if (granted) sendNotification({ title: "完成", body: "导出成功" });
```

需要按钮、进度条、富文本等高级能力时，需要用 `windows` crate 的 Toast API（`WinRT` + AppUserModelID），复杂度和兼容性都更高；先在插件能力范围内评估。

## 八、剪贴板

```ts
import { readText, writeText } from "@tauri-apps/plugin-clipboard-manager";

await writeText("hello");
console.log(await readText());
```

需要监听剪贴板变化时，使用 Win32 `AddClipboardFormatListener` + 窗口句柄（消息循环），或轮询对比。前者需要拿到 Tauri 窗口的 HWND（可通过 `window.hwnd()`，具体 API 以版本为准），属于进阶集成。

## 九、DPI 与多显示器

```ts
const scale = await getCurrentWindow().scaleFactor();
const monitor = await getCurrentWindow().currentMonitor();
```

```rust
let scale = window.scale_factor()?;
let monitor = window.current_monitor()?;
```

建议：

- 布局、窗口尺寸使用逻辑像素。
- 读取物理像素（如截图、Canvas）时乘以 `scale_factor`。
- 跨屏拖动监听 `ScaleFactorChanged`，按新比例重绘。
- 保存位置时记录显示器名称与逻辑坐标，恢复时校验。

## 十、UAC 与管理员权限

默认清单（asInvoker）：

```xml
<requestedExecutionLevel level="asInvoker" uiAccess="false" />
```

需要管理员权限时改为 `requireAdministrator`，并嵌入应用资源。常见做法是使用 `embed-resource` crate 在 `build.rs` 中嵌入 manifest：

```rust
// build.rs（示意，需按 embed-resource 文档配置）
fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_manifest_file("app.manifest");
        res.compile().unwrap();
    }
    tauri_build::build();
}
```

注意：

- 常驻管理员权限会放大安全风险，也影响拖放、自动更新、网络驱动器映射等行为。
- 更安全的做法是主程序普通权限，需要提权的操作用独立进程并显式提示。
- 安装器的提权是另一件事：`bundle.windows.nsis.installMode: "perMachine"` 决定安装范围。

## 十一、Windows Hello（进阶）

`windows` crate 提供 `UserConsentVerifier`：

```rust
#[cfg(target_os = "windows")]
pub async fn verify_user(message: &str) -> Result<bool, String> {
    use windows::core::HSTRING;
    use windows::Security::Credentials::UI::{
        UserConsentVerificationResult, UserConsentVerifier,
    };

    let op = UserConsentVerifier::RequestVerificationAsync(&HSTRING::from(message))
        .map_err(|e| e.to_string())?;
    let result = op.get().map_err(|e| e.to_string())?;

    Ok(matches!(
        result,
        UserConsentVerificationResult::Verified
    ))
}
```

需要启用对应 feature，并在支持 Hello 的设备上验证。`op.get()` 是阻塞等待；在异步命令中应放入 `spawn_blocking` 或使用异步 WinRT 适配。API 形态随 `windows` crate 版本变化，使用前按实际文档确认。

## 十二、卸载清理

如果应用写了注册表、文件关联、开机启动项：

- 优先通过安装器/插件管理，卸载时自动清理。
- 自写注册表时，在卸载流程中删除对应键。
- 不要删除用户数据目录，除非用户明确选择"同时删除数据"。
- 清理操作要可逆、可审计，避免误删其他应用键值。
