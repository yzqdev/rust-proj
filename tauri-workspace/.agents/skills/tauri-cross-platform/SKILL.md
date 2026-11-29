---
name: tauri-cross-platform
description: Tauri 2 的 macOS 与 Linux 适配：WKWebView、Bundle/Info.plist、签名与公证、DMG、entitlements、WebKitGTK 依赖、AppImage/deb/rpm、桌面入口与托盘差异。当需要跨平台构建、解决平台差异或准备多平台发布时使用。
---

# macOS 与 Linux 适配

## Overview

Tauri 用平台 WebView：macOS 是 WKWebView，Linux 是 WebKitGTK。与 Windows 的 WebView2 相比，两者在媒体、字体、沙盒、托盘、签名流程上都有差异。跨平台工作的重点不是写三套代码，而是：

- 把平台差异隔离在少量模块中。
- 在打包/签名/权限层面分别满足平台要求。
- 在目标平台或 CI 上实际构建验证，而不是假设。

## 平台差异总览

| 主题 | Windows | macOS | Linux |
|---|---|---|---|
| WebView | WebView2（Chromium） | WKWebView（Safari 内核） | WebKitGTK |
| 安装包 | NSIS / MSI | DMG / .app | AppImage / deb / rpm |
| 签名 | Authenticode 证书 | Apple Developer ID + 公证 | 通常不签名，靠仓库签名 |
| 沙盒 | 无强制 | App Sandbox（可选/上架需要） | 无 |
| 托盘 | 系统托盘 | 菜单栏图标 | 依赖 AppIndicator/StatusNotifier |
| 全局快捷键 | 支持 | 支持 | 部分桌面环境需额外配置 |
| 文件关联 | 注册表/安装器 | Info.plist | .desktop MIME |
| 权限声明 | 运行时按需 | Info.plist 用途描述 | 无统一声明 |

## macOS 适配

### Bundle 与 Info.plist

- `src-tauri/Info.plist` 可追加键值；Tauri 会与生成的 plist 合并。
- 访问摄像头、麦克风、文件、通讯录等需要在 Info.plist 写用途描述（`NSCameraUsageDescription` 等），否则系统会直接拒绝。
- 需要沙盒时配置 entitlements：网络客户端、文件读写范围、临时例外等。

### 签名与公证

发布流程：

1. 使用 Developer ID Application 证书签名 `.app`。
2. 打包 DMG。
3. 提交 Apple 公证（notarization）。
4. Staple 公证票据到应用。

Tauri 支持通过环境变量提供凭据：

```powershell
$env:APPLE_SIGNING_IDENTITY = "Developer ID Application: Example (TEAMID)"
$env:APPLE_ID = "you@example.com"
$env:APPLE_PASSWORD = "<app-specific-password>"
$env:APPLE_TEAM_ID = "TEAMID"
pnpm tauri build
```

不要把这些值写入仓库；CI 用 Secrets。

### DMG 与最低系统版本

- `bundle.targets` 包含 `dmg` / `app`。
- `bundle.macOS.minimumSystemVersion` 设置最低版本；API 使用要与最低版本匹配。
- 通用二进制（Intel + Apple Silicon）可用 `--target universal-apple-darwin`，需要安装两个 target。

### 菜单栏与通知

- 托盘在 macOS 是菜单栏图标，`iconAsTemplate: true` 可让图标跟随系统明暗。
- 通知需要用户授权；未签名的应用通知行为可能受限。
- 关闭窗口默认不退出应用是 macOS 习惯，建议配合菜单栏常驻。

## Linux 适配

### 系统依赖

Debian/Ubuntu 构建依赖（版本随发行版变化）：

```bash
sudo apt install libwebkit2gtk-4.1-dev \
  build-essential \
  curl \
  wget \
  file \
  libxdo-dev \
  libssl-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev
```

要点：

- Tauri 2 使用 `webkit2gtk-4.1`，不是旧版的 4.0。
- 托盘需要 `libayatana-appindicator3-dev`（或发行版对应的 appindicator 包）。
- 部分桌面环境需要安装扩展才显示托盘图标。
- 媒体播放依赖系统 GStreamer codec，不是 Tauri 能内置解决的。

### 打包格式

| 格式 | 特点 | 注意 |
|---|---|---|
| AppImage | 单文件、免安装 | 体积大；部分系统需 `--no-sandbox` 或 FUSE 支持 |
| deb | Debian/Ubuntu 包管理 | 依赖声明要写全 |
| rpm | Fedora/RHEL 系 | 与 deb 分别维护 |

`bundle.targets` 中指定格式，或在构建时用 `--bundles appimage,deb`。

### 桌面入口与文件关联

- `.desktop` 文件定义名称、图标、启动命令、MIME 类型。
- 文件关联通过 desktop entry 的 `MimeType` 与系统 MIME 数据库配合。
- 托盘、启动器图标需要合适的尺寸与主题。

### 文件权限

- Linux 文件权限严格；应用写入用户目录外的位置会失败。
- 使用 `app_data_dir`、`app_config_dir` 等标准目录，不要写 `/opt` 或 `/usr`。
- AppImage 运行时路径与安装目录不同，资源路径用 `resource_dir()` 解析。

## 跨平台代码组织

```text
src-tauri/src/
├── platform/
│   ├── mod.rs
│   ├── windows.rs
│   ├── macos.rs
│   └── linux.rs
```

```rust
// platform/mod.rs
#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "linux")]
mod linux;

pub fn platform_name() -> &'static str {
    #[cfg(target_os = "windows")]
    { "windows" }
    #[cfg(target_os = "macos")]
    { "macos" }
    #[cfg(target_os = "linux")]
    { "linux" }
}
```

原则：

- 平台无关接口放在 `platform/mod.rs`，各平台实现独立编译。
- Cargo 依赖用 `[target.'cfg(...)'.dependencies]` 隔离。
- 前端通过 `@tauri-apps/plugin-os` 的 `platform()` 做 UI 分支，而不是靠 UA 猜测。
- 不要假设某个平台一定有托盘、通知或快捷键支持；失败时给出降级方案。

## 跨平台测试

| 层级 | 方式 |
|---|---|
| Rust 业务逻辑 | `cargo test` 在任意平台可跑 |
| 前端组件 | Vitest，不依赖平台 |
| 打包验证 | 在目标平台或 CI runner 上实际构建 |
| 安装包 | 在干净虚拟机/容器中安装、启动、卸载 |
| 平台专属功能 | 托盘、通知、快捷键、文件关联必须在真机验证 |

本机为 Windows，macOS/Linux 的构建应使用 CI 或对应平台机器；不要仅凭 Windows 上的编译结果判断跨平台可用。

## References

- macOS 签名、公证、entitlements、Linux 依赖与打包细节：`references/macos-linux.md`
- 打包与发布：`../tauri-release/SKILL.md`
- 官方分发文档：https://v2.tauri.app/distribute/
