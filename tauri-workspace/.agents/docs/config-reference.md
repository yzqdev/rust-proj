# tauri.conf.json 与权限配置参考（Tauri 2）

本文件整理 Tauri 2 配置的常用字段。字段类型与默认值以官方 schema 为准：https://v2.tauri.app/reference/config/ 。实际项目可用 `pnpm tauri info`、编辑器对 `$schema` 的提示、以及 `src-tauri/gen/schemas/` 下的生成文件交叉验证。

## 一、配置文件位置与加载顺序

- 主配置：`src-tauri/tauri.conf.json`
- 平台覆盖：`src-tauri/tauri.windows.conf.json`、`tauri.macos.conf.json`、`tauri.linux.conf.json`（与主配置合并，平台文件优先）
- 构建时可通过 `--config` 传入 JSON 文件或内联 JSON 片段做覆盖
- 前端工程根目录的 `package.json` 不参与 Tauri 配置，但 `productName`、`version` 在模板中常与它保持一致

最小结构：

```json
{
  "$schema": "https://schema.tauri.app/config/2",
  "productName": "my-app",
  "version": "0.1.0",
  "identifier": "com.example.myapp",
  "build": {
    "beforeDevCommand": "pnpm dev",
    "devUrl": "http://localhost:1420",
    "beforeBuildCommand": "pnpm build",
    "frontendDist": "../dist"
  },
  "app": {
    "windows": [{ "label": "main", "title": "My App", "width": 1024, "height": 720 }],
    "security": { "csp": null }
  },
  "bundle": {
    "active": true,
    "targets": "all",
    "icon": ["icons/32x32.png", "icons/128x128.png", "icons/icon.ico"]
  }
}
```

## 二、顶层字段

| 字段 | 类型 | 说明 | 常见问题 |
|---|---|---|---|
| `productName` | string | 应用产品名，影响窗口默认标题、安装包名与可执行文件名 | 含中文、空格或特殊字符时可能影响安装器与路径，建议使用 ASCII 名称，展示名另设 |
| `version` | string | 应用版本（semver） | 省略时通常回退到 Cargo 包版本，但不同 CLI 版本行为可能不同，建议显式填写 |
| `identifier` | string | 反向域名标识，如 `com.example.app` | 修改后应用数据目录、单实例、更新标识都会变化；不要以 `.app` 结尾 |
| `mainBinaryName` | string | 主二进制名（较新 2.x 支持） | 旧版本不认识该字段，使用前确认 CLI 版本 |
| `build` | object | 前端构建与开发服务器配置 | 见下节 |
| `app` | object | 窗口、安全、托盘等应用级配置 | 见下节 |
| `bundle` | object | 打包与安装器配置 | 见下节 |
| `plugins` | object | 各插件自己的配置段，键名为插件名 | 字段由插件定义，不要凭空猜测 |

## 三、build 段

| 字段 | 类型 | 用途 | 说明 |
|---|---|---|---|
| `beforeDevCommand` | string \| object | `tauri dev` 前启动前端开发服务器 | 字符串形式为命令；对象形式含 `script`、`cwd`、`wait`（较新版本） |
| `devUrl` | string | 开发模式加载的前端地址 | 必须与 Vite 实际端口一致，通常是 `http://localhost:1420` |
| `beforeBuildCommand` | string \| object | `tauri build` 前执行前端生产构建 | 通常是 `pnpm build` |
| `frontendDist` | string | 打包时嵌入的前端产物目录 | 相对 `src-tauri`，Vite 项目通常是 `../dist` |
| `features` | string[] | 传给 Rust 端的 Cargo features | 与 `Cargo.toml` 的 feature 名对应 |
| `removeUnusedCommands` | boolean | 构建时移除未使用的命令（较新 2.x） | 可能影响动态调用，使用前确认版本与行为 |

常见错误：

- `devUrl` 端口与 Vite `server.port` 不一致 → 开发窗口白屏或连接失败。
- `frontendDist` 指向源码目录或错误层级 → 打包后白屏，控制台提示资源 404。
- `beforeDevCommand` 自身启动失败 → `tauri dev` 卡住等待端口，先单独运行前端命令确认。

## 四、app 段

### 4.1 app.windows

| 字段 | 类型 | 默认值（常见） | 说明 |
|---|---|---|---|
| `label` | string | `"main"` | 窗口唯一标识，权限与事件定位都依赖它 |
| `url` | string | `"index.html"` 或 `/` | 应用内路径或远程 URL |
| `title` | string | 产品名 | 窗口标题 |
| `width` / `height` | number | 800 / 600 | 逻辑像素 |
| `minWidth` / `minHeight` | number | 无 | 最小尺寸 |
| `maxWidth` / `maxHeight` | number | 无 | 最大尺寸 |
| `x` / `y` | number | 居中或系统决定 | 逻辑坐标 |
| `center` | boolean | false | 是否居中 |
| `resizable` | boolean | true | 是否可调整大小 |
| `maximizable` / `minimizable` / `closable` | boolean | true | 窗口按钮能力 |
| `fullscreen` | boolean | false | 启动即全屏 |
| `decorations` | boolean | true | 是否显示系统标题栏与边框；自定义标题栏时设为 false |
| `transparent` | boolean | false | 透明窗口；需前端背景透明配合 |
| `alwaysOnTop` | boolean | false | 置顶 |
| `skipTaskbar` | boolean | false | 不在任务栏显示 |
| `visible` | boolean | true | 是否初始可见；做启动优化时常设为 false，前端就绪后再 show |
| `focus` | boolean | true | 是否初始聚焦 |
| `shadow` | boolean | true | 窗口阴影（平台支持差异） |
| `theme` | string | 系统 | `light` / `dark` |
| `titleBarStyle` | string | 平台默认 | macOS 标题栏样式（`Visible` / `Transparent` / `Overlay`） |
| `hiddenTitle` | boolean | false | macOS 隐藏标题文字 |
| `dragDropEnabled` | boolean | true | 是否接收系统文件拖放；与前端 HTML5 拖放可能冲突 |
| `additionalBrowserArgs` | string | 无 | 传给 WebView2 的额外参数（Windows） |
| `backgroundColor` | string | 无 | 窗口背景色（较新 2.x） |
| `devtools` | boolean | 调试构建可用 | 是否允许开发者工具 |

### 4.2 app.security

| 字段 | 类型 | 用途 |
|---|---|---|
| `csp` | string \| null | 生产环境内容安全策略；`null` 表示不注入 |
| `devCsp` | string \| null | 开发环境 CSP，未设置时沿用 `csp` |
| `freezePrototype` | boolean | 冻结 `Object.prototype`，降低原型污染风险 |
| `dangerousDisableAssetCspModification` | boolean | 关闭 Tauri 对 CSP 的自动处理；除非明确知道后果，否则不要开启 |
| `assetProtocol` | object | 本地资源协议开关与允许范围 `{ "enable": true, "scope": ["$APPDATA/**"] }` |
| `capabilities` | array | 内联 capability，可为字符串标识或对象；通常改用独立文件 |
| `pattern` | object | 自定义协议过滤（较新 2.x），使用前查文档 |

### 4.3 app.trayIcon

静态托盘图标配置，支持 `iconPath`、`iconAsTemplate`（macOS）、`menuOnLeftClick`、`title`（macOS）、`tooltip` 等。需要动态菜单、点击事件时，通常改在 Rust 端用 `TrayIconBuilder` 创建，并启用 `tray-icon` feature。

### 4.4 app.withGlobalTauri

默认 `false`。设为 `true` 时前端可通过 `window.__TAURI__` 访问 API（无需打包器）。生产项目更推荐 `import { invoke } from '@tauri-apps/api/core'`，便于类型检查与 tree-shaking。

## 五、bundle 段

| 字段 | 类型 | 说明 |
|---|---|---|
| `active` | boolean | 是否执行打包，默认 true |
| `targets` | `"all"` \| string[] | `nsis`、`msi`、`deb`、`rpm`、`appimage`、`app`、`dmg` 等；`"all"` 表示当前平台全部可用格式 |
| `icon` | string[] | 图标文件列表，由 `tauri icon` 生成 |
| `resources` | string[] \| object | 随包附带资源；数组为路径，对象可做路径映射 |
| `externalBin` | string[] | 随包附带的外部可执行文件（sidecar），需按目标三元组命名 |
| `copyright` / `publisher` / `category` / `shortDescription` / `longDescription` / `homepage` | string | 安装器元数据 |
| `createUpdaterArtifacts` | boolean \| string | 生成自动更新所需产物；配合 updater 插件 |
| `windows` | object | Windows 安装器与签名配置 |
| `macOS` | object | 最低系统版本、签名、entitlements |
| `linux` | object | deb/rpm/AppImage 配置 |

### 5.1 bundle.windows

| 字段 | 说明 |
|---|---|
| `webviewInstallMode` | WebView2 安装方式：`downloadBootstrapper`（默认常见）、`embedBootstrapper`、`offlineInstaller`、`fixedRuntime`、`skip` |
| `nsis` | NSIS 安装器配置：`installMode`（`currentUser` / `perMachine` / `both`）、`languages`、`displayLanguageSelector`、`template`、`installerIcon`、`headerImage`、`sidebarImage`、`compression`、`startMenuFolder` |
| `wix` | MSI 配置：`language`、`template`、`license`、`bannerPath`、`dialogImagePath`、`skipWebviewInstall`、组件引用等 |
| `certificateThumbprint` | 证书指纹（Windows 代码签名） |
| `digestAlgorithm` | 摘要算法，常见 `sha256` |
| `timestampUrl` | 时间戳服务器 |
| `tsp` | 是否使用时间戳协议（按版本支持） |
| `signCommand` | 自定义签名命令（较新 2.x），适合 Azure Trusted Signing 等场景 |

### 5.2 bundle.macOS

`minimumSystemVersion`、`signingIdentity`、`hardenedRuntime`、`entitlements`、`providerShortName`、`exceptionDomain`、`frameworks`。公证通过环境变量或 CI 凭据完成，不要把凭据写入仓库。

### 5.3 bundle.linux

`deb`（`depends`、`files`、`desktopTemplate`）、`rpm`、`appimage`（`bundleMediaFramework` 等）。Linux 构建需要系统安装 WebKitGTK 等依赖，详见 `tauri-cross-platform` Skill。

## 六、Capabilities 与 Permissions

### 6.1 文件位置

```text
src-tauri/
├── capabilities/
│   └── default.json
├── permissions/          # 自定义权限（可选）
└── gen/
    └── schemas/          # 构建生成，供编辑器校验，不要手改
```

### 6.2 capability 文件字段

| 字段 | 类型 | 说明 |
|---|---|---|
| `$schema` | string | 通常指向 `../gen/schemas/desktop-schema.json` |
| `identifier` | string | capability 唯一标识，如 `default`、`main-window` |
| `description` | string | 说明用途 |
| `windows` | string[] | 生效的窗口 label 列表，如 `["main"]`；支持通配符（按版本） |
| `webviews` | string[] | 生效的 webview label（多 webview 场景） |
| `permissions` | array | 权限标识符字符串，或带 `allow`/`deny` 作用域的对象 |
| `platforms` | string[] | `windows` / `macOS` / `linux` / `android` / `ios` |
| `remote` | object | 允许远程 URL 使用这些权限，如 `{ "urls": ["https://example.com"] }` |
| `local` | boolean | 是否允许本地内容使用（默认 true） |

### 6.3 权限对象与作用域

```json
{
  "identifier": "default",
  "description": "主窗口默认权限",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "opener:default",
    {
      "identifier": "fs:allow-read-text-file",
      "allow": [{ "path": "$APPDATA/**" }]
    },
    {
      "identifier": "http:default",
      "allow": [{ "url": "https://api.example.com/*" }],
      "deny": [{ "url": "https://api.example.com/internal/*" }]
    }
  ]
}
```

要点：

- `core:default` 只覆盖核心基础能力；窗口、事件、WebView、路径等还有各自权限，例如 `core:window:allow-set-title`、`core:event:allow-listen`。具体标识符以 `src-tauri/gen/schemas/` 生成的列表为准。
- 文件路径变量（`$APPDATA`、`$APPCONFIG`、`$APPLOCALDATA`、`$RESOURCE`、`$TEMP` 等）由 Tauri path 体系解析，跨平台更安全。
- 权限最小化：只开放实际需要的命令与路径，避免 `fs:default` + 全盘 scope 这类组合。
- 前端报 "not allowed" 或 "permission denied" 时，先检查窗口 label 是否匹配、权限标识符是否拼写正确、作用域是否覆盖目标路径。

## 七、插件配置段

插件配置写在顶层 `plugins` 下，键名通常与 crate 名去掉 `tauri-plugin-` 前缀一致：

```json
{
  "plugins": {
    "updater": {
      "pubkey": "……",
      "endpoints": ["https://example.com/updates/{{target}}/{{arch}}/{{current_version}}"]
    },
    "deep-link": {
      "desktop": { "schemes": ["myapp"] }
    }
  }
}
```

插件配置字段由插件自身定义，必须以对应插件文档为准；不要因为其他插件有类似字段就推测存在。

## 八、常见配置错误对照

| 现象 | 可能原因 | 排查 |
|---|---|---|
| 开发窗口白屏 | `devUrl` 端口不对、前端未启动、CSP 拦截 | 浏览器访问 `devUrl`；看 WebView 控制台 |
| 打包后白屏 | `frontendDist` 错误、路由使用 history 且资源路径不匹配、CSP 拦截 | 检查 `dist` 内容；改用 hash 路由验证 |
| 前端调用 API 报权限错误 | capability 未覆盖窗口 label 或缺少权限 | 检查 `capabilities/*.json`、`gen/schemas` |
| 修改 `identifier` 后数据丢失 | 应用数据目录随 identifier 变化 | 迁移旧目录数据，或在发布前固定 identifier |
| 安装包生成失败 | WiX/NSIS 下载失败、图标缺失、`productName` 非法 | 看完整构建日志；先 `--no-bundle` 验证编译 |
| macOS 无法打开应用 | 未签名/未公证、Gatekeeper 拦截 | 本地开发可临时右键打开；发布需签名与公证 |
