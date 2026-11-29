# macOS 与 Linux 适配细节

## 一、macOS 应用结构

```text
MyApp.app/
└── Contents/
    ├── Info.plist
    ├── MacOS/
    │   └── my-app
    ├── Resources/
    │   ├── icon.icns
    │   └── ...
    └── _CodeSignature/
```

Tauri 生成 `.app` 后，`Info.plist` 由配置与 `src-tauri/Info.plist` 合并而来。

## 二、Info.plist 常用键

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN"
  "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>NSCameraUsageDescription</key>
  <string>用于扫描二维码</string>
  <key>NSMicrophoneUsageDescription</key>
  <string>用于语音输入</string>
  <key>NSDocumentsFolderUsageDescription</key>
  <string>用于打开和保存文档</string>
  <key>LSMinimumSystemVersion</key>
  <string>11.0</string>
</dict>
</plist>
```

用途描述必须真实、具体；缺失时系统会在首次访问时直接拒绝，且不会给出可操作的提示。

## 三、entitlements 与沙盒

开启 App Sandbox 时，需要声明能力：

```xml
<key>com.apple.security.app-sandbox</key>
<true/>
<key>com.apple.security.network.client</key>
<true/>
<key>com.apple.security.files.user-selected.read-write</key>
<true/>
```

要点：

- 沙盒下只能访问用户通过对话框选择的文件，或容器内目录。
- 需要长期访问用户选择的目录时，使用 security-scoped bookmarks。
- 开发阶段与上架 Mac App Store 的要求不同；上架需要更严格的沙盒与签名。
- entitlements 配置在 `bundle.macOS.entitlements`（字段以 schema 为准）。

## 四、签名

```powershell
$env:APPLE_SIGNING_IDENTITY = "Developer ID Application: Example (TEAMID)"
pnpm tauri build
```

验证：

```bash
codesign --verify --deep --strict --verbose=2 MyApp.app
spctl --assess --type execute --verbose MyApp.app
```

常见问题：

- 证书类型错误：开发用 Apple Development，分发用 Developer ID Application。
- 签名后修改了 `.app` 内容，签名失效，需要重新签。
- 依赖的 sidecar/动态库也要签名；`--deep` 只是检查，不代表正确。

## 五、公证

条件：

- 已用 Developer ID 签名。
- 开启 hardened runtime（`bundle.macOS.hardenedRuntime: true`，字段以 schema 为准）。
- 提供 Apple ID + app-specific password + Team ID，或 App Store Connect API Key。

Tauri 可在构建时自动提交公证并 staple；CI 中通过 Secrets 注入：

```yaml
env:
  APPLE_ID: ${{ secrets.APPLE_ID }}
  APPLE_PASSWORD: ${{ secrets.APPLE_PASSWORD }}
  APPLE_TEAM_ID: ${{ secrets.APPLE_TEAM_ID }}
  APPLE_SIGNING_IDENTITY: ${{ secrets.APPLE_SIGNING_IDENTITY }}
```

公证失败常见原因：

- 未签名或签名不完整。
- entitlements 与代码行为不匹配。
- 包含不允许的 API 或未声明用途。
- 网络问题导致上传/查询超时。

## 六、DMG

- `bundle.targets` 加 `dmg`，或 `--bundles dmg`。
- DMG 是分发容器，签名与公证针对 `.app`；DMG 本身也可签名。
- 用户首次打开可能触发 Gatekeeper；公证 + staple 后体验最佳。
- 自动更新通常以 `.app.tar.gz` 或更新器格式分发，不是 DMG。

## 七、通用二进制

```bash
rustup target add aarch64-apple-darwin x86_64-apple-darwin
pnpm tauri build --target universal-apple-darwin
```

注意：

- 依赖 crate 必须支持两个架构。
- sidecar 二进制也要提供双架构或 universal 版本。
- 构建时间与产物体积会增加。

## 八、Linux 依赖

以 Ubuntu/Debian 为例：

```bash
sudo apt update
sudo apt install libwebkit2gtk-4.1-dev \
  build-essential curl wget file libxdo-dev libssl-dev \
  libayatana-appindicator3-dev librsvg2-dev
```

不同发行版包名不同：

| 发行版 | WebKitGTK 包 | 托盘包 |
|---|---|---|
| Ubuntu 22.04+ | `libwebkit2gtk-4.1-dev` | `libayatana-appindicator3-dev` |
| Fedora | `webkit2gtk4.1-devel` | `libappindicator-gtk3-devel` |
| Arch | `webkit2gtk-4.1` | `libappindicator-gtk3` |

构建前确认：

```bash
pkg-config --modversion webkit2gtk-4.1
```

## 九、Linux 打包

### AppImage

```bash
pnpm tauri build --bundles appimage
```

特点：

- 单文件，双击运行。
- 依赖 FUSE；部分环境需要 `--appimage-extract-and-run`。
- 体积较大，包含运行时依赖。
- 媒体播放可能依赖系统 GStreamer。

### deb

```bash
pnpm tauri build --bundles deb
```

`bundle.linux.deb` 可配置 `depends`、`desktopTemplate`、`files`。安装：

```bash
sudo dpkg -i my-app_0.1.0_amd64.deb
sudo apt --fix-broken install
```

### rpm

```bash
pnpm tauri build --bundles rpm
```

适合 Fedora/RHEL 系；依赖声明与 deb 分开维护。

## 十、桌面入口（.desktop）

```ini
[Desktop Entry]
Type=Application
Name=My App
Exec=/usr/bin/my-app %U
Icon=my-app
Terminal=false
Categories=Utility;
MimeType=text/markdown;
```

要点：

- `Exec` 使用安装后的路径；AppImage 由打包工具生成。
- `MimeType` 与文件关联配合。
- 图标放在系统图标主题目录或 hicolor 尺寸目录。
- 托盘图标在 GNOME 上可能需要 AppIndicator 扩展。

## 十一、文件权限与路径

- 用户数据写 `$XDG_DATA_HOME`（通常 `~/.local/share`），配置写 `$XDG_CONFIG_HOME`（通常 `~/.config`）。
- Tauri 的 `app_data_dir` / `app_config_dir` 已按平台解析，优先使用。
- 不要假设 `/tmp` 可执行；部分系统挂载 `noexec`。
- AppImage 的解压目录是临时的，不要把数据写在那里。

## 十二、平台专属功能差异

| 功能 | macOS | Linux |
|---|---|---|
| 托盘 | 菜单栏图标，支持模板图标 | 依赖 AppIndicator/StatusNotifier |
| 全局快捷键 | 需辅助功能权限（部分组合） | X11 较稳定，Wayland 支持有限 |
| 通知 | 需授权，签名应用更稳定 | 依赖通知 daemon |
| 文件关联 | Info.plist / LaunchServices | .desktop + MIME 数据库 |
| 开机启动 | LaunchAgent | systemd user service / autostart |
| 深链接 | CFBundleURLTypes | .desktop MimeType / xdg-open |

Wayland 下全局快捷键、窗口定位、托盘行为与 X11 差异明显，必须在目标桌面环境验证。
