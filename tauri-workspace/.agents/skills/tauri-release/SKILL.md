---
name: tauri-release
description: Tauri 2 打包、签名、发布与自动更新：Debug/Release 构建、NSIS/MSI、DMG、AppImage/deb/rpm、图标与资源、Windows/macOS 签名与公证、版本管理、updater 插件、更新服务器、GitHub Releases 与 CI。当需要生成安装包、配置签名、实现自动更新或搭建多平台发布流水线时使用。
---

# 打包、签名、发布与更新

## Overview

发布一条 Tauri 应用需要四件事：

1. **构建**：前端产物 + Rust Release 编译 + 安装器。
2. **签名**：让系统信任应用（Windows Authenticode、macOS Developer ID）。
3. **分发**：安装包或更新源（网站、GitHub Releases、对象存储）。
4. **更新**：updater 插件 + 签名密钥 + 版本清单。

Windows 是重点平台，macOS/Linux 作为补充；三者的签名与安装器差异很大，不要用同一套流程套用。

## 构建

```powershell
# 仅验证 Release 编译
pnpm tauri build --no-bundle

# 完整打包（当前平台全部目标）
pnpm tauri build

# 指定安装器
pnpm tauri build --bundles nsis
pnpm tauri build --bundles msi
pnpm tauri build --bundles nsis,msi

# Debug 打包，便于排查 Release 问题
pnpm tauri build --debug
```

产物：

```text
src-tauri/target/release/
├── my-app.exe
└── bundle/
    ├── nsis/my-app_0.1.0_x64-setup.exe
    └── msi/my-app_0.1.0_x64_en-US.msi
```

## 安装包格式

| 平台 | 格式 | 特点 |
|---|---|---|
| Windows | NSIS（`.exe`） | 体积小、安装模式灵活、支持每用户/每机器 |
| Windows | MSI | 企业分发、组策略友好，依赖 WiX |
| macOS | DMG | 拖拽安装 |
| macOS | `.app` | 应用包，常作为更新产物 |
| Linux | AppImage | 单文件、免安装 |
| Linux | deb | Debian/Ubuntu |
| Linux | rpm | Fedora/RHEL |

配置：

```json
{
  "bundle": {
    "active": true,
    "targets": ["nsis", "msi"],
    "icon": ["icons/32x32.png", "icons/128x128.png", "icons/icon.ico"],
    "resources": ["resources/**/*"],
    "windows": {
      "nsis": {
        "installMode": "currentUser",
        "languages": ["SimpChinese", "English"],
        "displayLanguageSelector": true
      }
    }
  }
}
```

`installMode`：

- `currentUser`：安装到用户目录，无需管理员权限。
- `perMachine`：安装到全局目录，需要提权。
- `both`：安装时让用户选择。

## 图标与资源

```powershell
pnpm tauri icon .\app-icon.png
```

- 输入建议 1024×1024 PNG，带透明背景。
- 生成 `src-tauri/icons/` 下的 `.ico`、`.icns`、多尺寸 PNG。
- 检查 `tauri.conf.json` 的 `bundle.icon` 是否包含生成的 `.ico` 与 `.icns`。

资源：

- `bundle.resources` 把文件随包分发，运行时用 `app.path().resolve("...", BaseDirectory::Resource)` 定位。
- sidecar 用 `bundle.externalBin`，按目标三元组命名（如 `my-tool-x86_64-pc-windows-msvc.exe`）。

## 版本管理

三个位置需要一致：

- `package.json` 的 `version`
- `src-tauri/tauri.conf.json` 的 `version`
- `src-tauri/Cargo.toml` 的 `package.version`（如果配置省略 version）

建议用脚本或 CI 统一更新，避免安装包版本与更新器判断不一致。更新器按 semver 比较，版本号必须递增。

## Windows 签名

```json
{
  "bundle": {
    "windows": {
      "certificateThumbprint": "……",
      "digestAlgorithm": "sha256",
      "timestampUrl": "http://timestamp.digicert.com"
    }
  }
}
```

或使用较新版本的自定义签名命令 `signCommand`（适合 Azure Trusted Signing 等）。字段与支持版本以当前 schema 与官方文档为准。

验证：

```powershell
Get-AuthenticodeSignature .\src-tauri\target\release\bundle\nsis\my-app_0.1.0_x64-setup.exe
```

未签名安装包会触发 SmartScreen 警告；正式发布应签名。

## macOS 签名与公证

```powershell
$env:APPLE_SIGNING_IDENTITY = "Developer ID Application: Example (TEAMID)"
$env:APPLE_ID = "you@example.com"
$env:APPLE_PASSWORD = "<app-specific-password>"
$env:APPLE_TEAM_ID = "TEAMID"
pnpm tauri build
```

要点：

- 使用 Developer ID Application 证书签名。
- 开启 hardened runtime；按需配置 entitlements。
- 构建后公证并 staple，否则 Gatekeeper 会拦截。
- 凭据只放 CI Secrets，不写入仓库。

## Linux 打包

```powershell
pnpm tauri build --bundles appimage,deb
```

- 构建机需要 WebKitGTK 等依赖（见 `tauri-cross-platform`）。
- AppImage 依赖 FUSE；部分环境需要 `--appimage-extract-and-run`。
- deb/rpm 的依赖声明要覆盖运行时库。

## 自动更新（updater）

### 1. 生成签名密钥

```powershell
pnpm tauri signer generate -w $env:USERPROFILE\.tauri\my-app.key
```

会生成私钥与公钥。私钥只保存在本机/CI Secrets；公钥写入配置。

### 2. 配置

```json
{
  "bundle": {
    "createUpdaterArtifacts": true
  },
  "plugins": {
    "updater": {
      "pubkey": "……公钥内容……",
      "endpoints": [
        "https://example.com/updates/{{target}}/{{arch}}/{{current_version}}"
      ]
    }
  }
}
```

占位符 `{{target}}`、`{{arch}}`、`{{current_version}}` 由更新器替换。

### 3. Rust 初始化

```rust
tauri::Builder::default()
    .plugin(tauri_plugin_updater::Builder::new().build())
```

### 4. 前端检查与安装

```ts
import { check } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";

const update = await check();
if (update) {
  await update.downloadAndInstall((event) => {
    if (event.event === "Progress") {
      console.log(event.data.chunkLength);
    }
  });
  await relaunch();
}
```

需要 `updater:default` 与 `process:default` 权限。

### 5. 构建带签名产物

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = Get-Content $env:USERPROFILE\.tauri\my-app.key -Raw
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = "<password>"
pnpm tauri build
```

产物中包含更新签名文件（如 `.sig`），与安装包一起上传。

### 6. 更新服务器

最小方案：静态文件服务器返回 JSON 清单：

```json
{
  "version": "0.2.0",
  "notes": "修复若干问题",
  "pub_date": "2026-11-27T00:00:00Z",
  "platforms": {
    "windows-x86_64": {
      "signature": "……",
      "url": "https://example.com/updates/my-app_0.2.0_x64-setup.exe"
    }
  }
}
```

更新器会按平台/架构选择对应条目；签名必须由同一私钥生成。也可以使用 Tauri 的静态 JSON 端点约定，按 `{{target}}/{{arch}}/{{current_version}}` 返回。

## CI/CD

GitHub Actions + `tauri-apps/tauri-action`：

```yaml
name: release
on:
  push:
    tags: ["v*"]

jobs:
  build:
    strategy:
      fail-fast: false
      matrix:
        platform: [windows-latest, ubuntu-22.04, macos-latest]
    runs-on: ${{ matrix.platform }}
    steps:
      - uses: actions/checkout@v4

      - uses: pnpm/action-setup@v4
        with:
          version: 12

      - uses: actions/setup-node@v4
        with:
          node-version: 22
          cache: pnpm

      - uses: dtolnay/rust-toolchain@stable

      - name: Install Linux deps
        if: matrix.platform == 'ubuntu-22.04'
        run: |
          sudo apt-get update
          sudo apt-get install -y libwebkit2gtk-4.1-dev libayatana-appindicator3-dev \
            librsvg2-dev patchelf

      - run: pnpm install --frozen-lockfile

      - uses: tauri-apps/tauri-action@v0
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
          TAURI_SIGNING_PRIVATE_KEY: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY }}
          TAURI_SIGNING_PRIVATE_KEY_PASSWORD: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY_PASSWORD }}
        with:
          tagName: ${{ github.ref_name }}
          releaseName: "My App ${{ github.ref_name }}"
          releaseDraft: true
          prerelease: false
```

要点：

- Node 版本按项目要求；示例为 22，本机是 26，CI 用 LTS 即可。
- Linux 依赖包名随 runner 版本变化。
- 签名凭据全部用 Secrets。
- 先生成 draft release，人工确认后再发布。
- 自动更新要求发布产物与 `latest.json` 一致。

## 发布前检查清单

1. 版本号三处一致且递增。
2. 图标齐全，安装包名称与产品名符合预期。
3. Windows 安装包已签名，SmartScreen 行为可接受。
4. macOS 已签名并公证，Gatekeeper 可通过。
5. Linux 依赖声明正确，AppImage 可运行。
6. 自动更新：旧版本能检测并安装新版本，签名验证通过。
7. 卸载不残留注册表/文件关联（按产品要求）。
8. 隐私政策、许可证、第三方声明齐全。
9. 发布说明包含变更与已知问题。

## References

- 打包、签名、updater、CI 的详细配置：`references/packaging-signing-updater.md`
- macOS/Linux 细节：`../tauri-cross-platform/SKILL.md`
- Windows 集成：`../tauri-windows/SKILL.md`
- 官方分发文档：https://v2.tauri.app/distribute/
