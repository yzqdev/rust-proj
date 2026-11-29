---
name: tauri-windows
description: Tauri 2 在 Windows 上的系统集成：WebView2、windows-rs、注册表、文件关联、右键菜单、开机启动、单实例、托盘通知、剪贴板、进程/系统信息、电源管理、DPI、UAC 与安装包。当需要调用 Windows API 或实现 Windows 专属桌面功能时使用。
---

# Windows 系统集成

## Overview

Windows 是 Tauri 桌面应用的主要目标平台。大部分通用能力（窗口、托盘、通知、快捷键）优先用 Tauri API 或官方插件；只有插件没有覆盖、或需要深度系统集成时，才直接在 Rust 后端调用 Windows API。

基本分层：

```text
前端（Vue/React）
  → Tauri Command（平台无关接口）
      → Windows 模块（#[cfg(target_os = "windows")]）
          → windows-rs / winreg / 系统插件
```

平台无关命令保持稳定，Windows 实现放在独立模块，避免 macOS/Linux 编译失败。

## WebView2

- Tauri 在 Windows 使用 WebView2，依赖机器上的 WebView2 Runtime（本机 158.x 已安装）。
- 发布时通过 `bundle.windows.webviewInstallMode` 选择安装策略：`downloadBootstrapper`、`embedBootstrapper`、`offlineInstaller`、`fixedRuntime`、`skip`。
- 企业内网或离线环境应使用离线安装器或固定运行时，避免安装时联网失败。
- 调试可用 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222`，用浏览器连接调试。

## 什么时候直接用 Windows API

| 需求 | 优先方案 | 需要 Windows API 的情况 |
|---|---|---|
| 托盘/通知/快捷键 | Tauri 插件 | 需要自定义通知按钮、分组、进度条 |
| 开机启动 | `autostart` 插件 | 需要写自定义注册表项或计划任务 |
| 单实例 | `single-instance` 插件 | 需要跨会话/服务级互斥 |
| 文件关联 | `bundle.fileAssociations` | 需要动态注册、上下文菜单 |
| 系统信息 | `os` 插件 / `sysinfo` | 需要特定 Win32 指标 |
| 电源管理 | 无 | 阻止休眠、显示器常亮 |
| 窗口管理 | Tauri 窗口 API | 需要 Win32 窗口样式、置顶层级 |
| 剪贴板 | `clipboard-manager` 插件 | 需要监听剪贴板变化、复杂格式 |

## windows-rs 接入

```toml
[target.'cfg(windows)'.dependencies]
windows = { version = "0.58", features = [
    "Win32_Foundation",
    "Win32_System_Power",
    "Win32_UI_WindowsAndMessaging",
] }
```

版本以 `cargo add windows --features ...` 的结果为准；feature 必须按用到的模块开启，否则会出现"找不到类型"。

示例：阻止系统休眠（放映/长任务场景）：

```rust
#[cfg(target_os = "windows")]
pub fn keep_awake(enable: bool) -> Result<(), String> {
    use windows::Win32::System::Power::{
        SetThreadExecutionState, ES_CONTINUOUS, ES_SYSTEM_REQUIRED,
    };

    let flags = if enable {
        ES_CONTINUOUS | ES_SYSTEM_REQUIRED
    } else {
        ES_CONTINUOUS
    };

    let previous = unsafe { SetThreadExecutionState(flags) };
    if previous == windows::Win32::System::Power::EXECUTION_STATE(0) {
        return Err("SetThreadExecutionState failed".into());
    }
    Ok(())
}
```

注意：`SetThreadExecutionState` 作用于线程，需在长期存活的线程上调用；任务结束后要恢复。

## 注册表

优先使用 `winreg`：

```toml
[target.'cfg(windows)'.dependencies]
winreg = "0.52"
```

```rust
#[cfg(target_os = "windows")]
pub fn save_setting(key: &str, value: &str) -> std::io::Result<()> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (app, _) = hkcu.create_subkey(r"Software\MyApp")?;
    app.set_value(key, &value)?;
    Ok(())
}
```

原则：

- 用户级设置写 `HKEY_CURRENT_USER\Software\<公司>\<应用>`，不需要管理员权限。
- 不要随意写 `HKEY_LOCAL_MACHINE`、`HKEY_CLASSES_ROOT`；这些需要管理员权限且影响全系统。
- 修改注册表属于危险操作，必须先向用户说明并获得授权；测试时使用可回滚的键。
- 读不到值时返回默认值，不要 `unwrap` 导致启动崩溃。

## 文件关联与右键菜单

静态文件关联：

```json
{
  "bundle": {
    "fileAssociations": [
      {
        "ext": ["md"],
        "name": "Markdown Document",
        "description": "Markdown 文档",
        "role": "Editor",
        "mimeType": "text/markdown"
      }
    ]
  }
}
```

安装器会注册关联；应用启动时从命令行参数或单实例回调中拿到文件路径。

右键菜单属于注册表级集成（`Software\Classes\*\shell\...`），影响所有文件，风险高。除非产品明确需要，否则不默认实现；实现时必须：

- 提供卸载时清理逻辑。
- 限制菜单出现的文件类型。
- 避免写入用户未确认的全局键。

## 开机启动、单实例与托盘

| 能力 | 方案 |
|---|---|
| 开机启动 | `tauri-plugin-autostart`（Windows 写 `HKCU\...\Run`） |
| 单实例 | `tauri-plugin-single-instance`，尽早注册 |
| 托盘 | Tauri `TrayIconBuilder` + `tray-icon` feature |
| 通知 | `tauri-plugin-notification` |
| 全局快捷键 | `tauri-plugin-global-shortcut` |
| 剪贴板 | `tauri-plugin-clipboard-manager` |

这些插件的具体用法见 `tauri-window` Skill 与 `../../docs/plugins-catalog.md`。

## 系统信息与进程

`sysinfo`：

```toml
sysinfo = "0.33"
```

```rust
use sysinfo::System;

#[tauri::command]
pub fn memory_usage() -> (u64, u64) {
    let mut sys = System::new_all();
    sys.refresh_memory();
    (sys.used_memory(), sys.total_memory())
}
```

进程管理：

- 只读信息（进程列表、CPU、内存）用 `sysinfo`。
- 不要通过 `shell` 执行 `taskkill` 等系统命令；需要终止进程时用 Windows API 并校验目标。
- 服务管理（Windows Service）属于高权限操作，普通桌面应用通常不需要。

## DPI、多显示器与主题

- 使用逻辑像素 API（`LogicalSize`、`LogicalPosition`），让 Tauri/tao 处理 DPI。
- 监听 `ScaleFactorChanged`，跨显示器移动时更新 Canvas/图片尺寸。
- 多显示器坐标可为负；保存窗口位置时记录显示器信息。
- 系统主题可通过 `window.theme()` 读取；跟随系统变化监听 `ThemeChanged`（按平台支持）。
- 暗色模式建议由前端 `html.dark` 统一控制，Rust 只负责读取系统偏好。

## UAC 与管理员权限

- Tauri 应用默认以当前用户权限运行（asInvoker），这是推荐方式。
- 安装器可通过 `bundle.windows.nsis.installMode: "perMachine"` 请求管理员权限安装到全局目录。
- 应用本身需要管理员权限时，需要嵌入自定义 Windows manifest（`requestedExecutionLevel`），通常通过 `embed-resource` 或构建脚本实现；这会显著影响用户体验与安全性，需谨慎评估。
- 不要让整个应用常驻管理员权限；需要提权的单个操作应拆成独立进程并明确提示。

## Windows Hello（进阶）

Windows Hello 可通过 `windows` crate 的 `Security::Credentials::UI::UserConsentVerifier` 调用，返回用户是否通过验证。适用场景：解锁敏感操作、二次确认。

注意事项：

- API 可用性依赖系统版本与设备（PIN/指纹/人脸）。
- 必须在 UI 线程/异步环境中正确调用，失败时降级到密码验证。
- 该能力需要自行验证，不属于 Tauri 官方封装。

## 安装包与签名

- 安装包：NSIS（`.exe`）与 MSI（`.msi`），在 `bundle.targets` 指定。
- 代码签名：`bundle.windows.certificateThumbprint` + 时间戳服务，或较新版本的 `signCommand`。
- 未签名应用会触发 SmartScreen 警告；发布版应签名。
- 卸载程序由安装器生成；如果写了注册表/文件关联，确保卸载时清理。

## References

- windows-rs、winreg、电源、文件关联、进程信息的详细代码：`references/windows-api.md`
- 窗口/托盘/菜单：`../tauri-window/SKILL.md`
- 打包签名：`../tauri-release/SKILL.md`
- 官方 Windows 安装器文档：https://v2.tauri.app/distribute/windows-installer/
