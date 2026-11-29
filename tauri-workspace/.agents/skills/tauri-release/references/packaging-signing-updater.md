# 打包、签名与自动更新细节

## 一、构建命令与产物

```powershell
pnpm tauri build
```

执行顺序：

1. `beforeBuildCommand`（通常是 `pnpm build`）
2. 前端产物写入 `frontendDist`
3. Rust Release 编译
4. 生成安装器与更新产物

常用参数：

| 参数 | 作用 |
|---|---|
| `--debug` | 使用 Debug profile，保留调试信息 |
| `--no-bundle` | 只编译，不生成安装包 |
| `--bundles nsis,msi` | 指定安装器格式 |
| `--target x86_64-pc-windows-msvc` | 指定目标三元组 |
| `--config <json>` | 覆盖配置（可内联 JSON） |
| `--verbose` | 详细日志 |

## 二、NSIS 配置

```json
{
  "bundle": {
    "windows": {
      "nsis": {
        "installMode": "currentUser",
        "languages": ["SimpChinese", "English"],
        "displayLanguageSelector": true,
        "compression": "lzma",
        "startMenuFolder": "My App",
        "installerIcon": "icons/icon.ico",
        "headerImage": "icons/installer-header.bmp",
        "sidebarImage": "icons/installer-sidebar.bmp"
      }
    }
  }
}
```

注意：

- `perMachine` 需要管理员权限，企业部署常见；`currentUser` 更适合个人用户。
- 语言文件与图片路径相对于 `src-tauri`。
- 安装目录、快捷方式、卸载信息由 NSIS 模板生成；自定义模板需维护兼容性。

## 三、MSI（WiX）配置

```json
{
  "bundle": {
    "windows": {
      "wix": {
        "language": "zh-CN",
        "skipWebviewInstall": false,
        "license": "LICENSE.rtf",
        "bannerPath": "icons/banner.bmp",
        "dialogImagePath": "icons/dialog.bmp"
      }
    }
  }
}
```

- MSI 依赖 WiX 工具链，首次构建可能下载组件。
- 企业环境常用 MSI + 组策略分发。
- `license` 需要 RTF（WiX 要求），不是纯文本。

## 四、图标

```powershell
pnpm tauri icon .\app-icon.png
```

生成内容：

```text
src-tauri/icons/
├── 32x32.png
├── 128x128.png
├── 128x128@2x.png
├── icon.icns
├── icon.ico
└── Square*Logo.png（Windows Store）
```

检查 `tauri.conf.json` 的 `bundle.icon` 是否包含所需文件。Windows 安装器与任务栏使用 `.ico`，macOS 使用 `.icns`。

## 五、资源与 sidecar

资源：

```json
{
  "bundle": {
    "resources": {
      "resources/config.json": "config.json",
      "resources/templates/**/*": "templates/"
    }
  }
}
```

运行时：

```rust
use tauri::Manager;

let path = app
    .path()
    .resolve("config.json", tauri::path::BaseDirectory::Resource)?;
```

sidecar：

```json
{
  "bundle": {
    "externalBin": ["binaries/my-tool"]
  }
}
```

文件需按目标三元组命名，例如：

```text
src-tauri/binaries/my-tool-x86_64-pc-windows-msvc.exe
```

调用时通过 `tauri_plugin_shell` 的 sidecar API，或自行解析路径。sidecar 也要签名。

## 六、Windows 代码签名

### 配置证书指纹

```json
{
  "bundle": {
    "windows": {
      "certificateThumbprint": "A1B2C3...",
      "digestAlgorithm": "sha256",
      "timestampUrl": "http://timestamp.digicert.com"
    }
  }
}
```

证书需已安装到当前用户/机器的证书存储。CI 中通常通过 `signtool` 或托管签名服务完成。

### 自定义签名命令

较新的 Tauri 2.x 支持 `signCommand`，可接入 Azure Trusted Signing、HSM 等：

```json
{
  "bundle": {
    "windows": {
      "signCommand": "trusted-signing-cli -e https://example.codesigning.azure.net -a MyAccount -c MyProfile -d MyApp %1"
    }
  }
}
```

字段名、占位符与支持版本以官方文档和 schema 为准；不同版本行为可能变化。

### 验证

```powershell
Get-AuthenticodeSignature .\bundle\nsis\my-app_0.1.0_x64-setup.exe | Format-List
```

关注 `Status`、`SignerCertificate`、时间戳。

## 七、macOS 签名与公证

### 签名

```powershell
$env:APPLE_SIGNING_IDENTITY = "Developer ID Application: Example (TEAMID)"
pnpm tauri build
```

### 公证

```powershell
$env:APPLE_ID = "you@example.com"
$env:APPLE_PASSWORD = "<app-specific-password>"
$env:APPLE_TEAM_ID = "TEAMID"
pnpm tauri build
```

Tauri 会在支持的环境中提交公证并 staple。也可手动：

```bash
xcrun notarytool submit MyApp.dmg --apple-id "$APPLE_ID" --password "$APPLE_PASSWORD" --team-id "$APPLE_TEAM_ID" --wait
xcrun stapler staple MyApp.app
```

### 验证

```bash
codesign --verify --deep --strict --verbose=2 MyApp.app
spctl --assess --type execute --verbose MyApp.app
xcrun stapler validate MyApp.app
```

## 八、自动更新配置

### 1. 生成密钥

```powershell
pnpm tauri signer generate -w $env:USERPROFILE\.tauri\my-app.key
```

输出公钥（写入配置）与私钥文件。私钥内容形如多行文本，CI 中用 Secret 保存。

### 2. 启用更新产物

```json
{
  "bundle": {
    "createUpdaterArtifacts": true
  },
  "plugins": {
    "updater": {
      "pubkey": "……",
      "endpoints": ["https://example.com/updates/{{target}}/{{arch}}/{{current_version}}"]
    }
  }
}
```

`createUpdaterArtifacts` 也可以设置为兼容模式（如 `"v1Compatible"`），具体值以 schema 为准。

### 3. 权限

```json
{
  "identifier": "default",
  "windows": ["main"],
  "permissions": ["core:default", "updater:default", "process:default"]
}
```

### 4. 前端流程

```ts
import { check } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import { ask } from "@tauri-apps/plugin-dialog";

export async function checkForUpdates() {
  const update = await check();
  if (!update) return;

  const yes = await ask(`发现新版本 ${update.version}，是否更新？`, { title: "更新" });
  if (!yes) return;

  let downloaded = 0;
  let total = 0;
  await update.downloadAndInstall((event) => {
    switch (event.event) {
      case "Started":
        total = event.data.contentLength ?? 0;
        break;
      case "Progress":
        downloaded += event.data.chunkLength;
        console.log(`下载中 ${total ? Math.round((downloaded / total) * 100) : 0}%`);
        break;
      case "Finished":
        console.log("下载完成");
        break;
    }
  });

  await relaunch();
}
```

### 5. 更新清单

静态 JSON（按平台）：

```json
{
  "version": "0.2.0",
  "notes": "修复导出崩溃；优化启动速度",
  "pub_date": "2026-11-27T10:00:00Z",
  "platforms": {
    "windows-x86_64": {
      "signature": "<.sig 文件内容>",
      "url": "https://cdn.example.com/my-app_0.2.0_x64-setup.exe"
    },
    "darwin-aarch64": {
      "signature": "<.sig 内容>",
      "url": "https://cdn.example.com/my-app_0.2.0_aarch64.app.tar.gz"
    },
    "linux-x86_64": {
      "signature": "<.sig 内容>",
      "url": "https://cdn.example.com/my-app_0.2.0_amd64.AppImage.tar.gz"
    }
  }
}
```

要点：

- `version` 必须大于当前版本。
- `signature` 是构建产物旁的 `.sig` 内容，不是安装包哈希。
- URL 必须是 HTTPS 且可公开访问（或内网可达）。
- 平台键名以 updater 文档为准，常见为 `windows-x86_64`、`darwin-aarch64`、`linux-x86_64`。

### 6. 更新流程与回滚

1. 发布前保留上一版本安装包与签名。
2. 更新服务器先上传产物，再更新清单（避免清单指向不存在的文件）。
3. 灰度发布：先让部分用户拿到清单，观察崩溃率。
4. 回滚：把清单版本改回旧版，或下架更新；已升级用户需要提供旧版下载。
5. 更新失败时应用应能继续以旧版本运行，不要阻塞启动。

## 九、CI 注意事项

- 版本号从 tag 推导并写入三处配置；不要手工改漏。
- 缓存 pnpm store 与 Cargo registry/target，缩短构建时间。
- Linux runner 的依赖包名随镜像变化，失败时看安装日志。
- macOS 签名/公证需要 Secrets，且 runner 需安装证书。
- Windows 签名证书不要以文件形式提交；使用 Secrets 或托管签名。
- 先产出 draft release，人工验证后再发布。

## 十、发布故障排查

| 现象 | 可能原因 | 处理 |
|---|---|---|
| 安装包未生成 | WiX/NSIS 下载失败、图标缺失 | 看完整日志；先 `--no-bundle` |
| 安装时提示未知发布者 | 未签名/证书不受信任 | 检查签名与证书链 |
| macOS 无法打开 | 未公证、entitlements 不匹配 | 公证日志与 `spctl` |
| 更新检测不到 | 版本未递增、清单 URL 错、平台键错 | 用浏览器访问清单 |
| 更新下载失败 | URL 404、CSP/网络、代理 | 检查 CDN 与代理 |
| 更新签名错误 | 公钥与私钥不匹配、产物未签名 | 重新生成/构建 |
| 更新后白屏 | 新版前端资源问题 | 保留回滚版本；用 `--debug` 构建复现 |
