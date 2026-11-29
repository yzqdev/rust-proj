# Capabilities、Permissions、Scopes 与 CSP 详解

## 一、权限解析流程

```text
前端调用 API
  → 找到该 API 对应的命令（core 或 plugin）
  → 查当前 webview 匹配的 capabilities
  → 合并所有匹配 capability 的 permissions
  → 检查是否包含该命令的 allow 权限
  → 检查 scope 是否允许本次参数
  → 通过则执行，否则返回权限错误
```

因此三件事必须同时成立：**窗口匹配、权限存在、范围覆盖**。

## 二、窗口与来源匹配

```json
{
  "identifier": "settings-window",
  "description": "设置窗口：只读配置",
  "windows": ["settings"],
  "permissions": ["core:default", "fs:allow-read-text-file"]
}
```

- `windows` 是 label 列表，支持通配符的版本行为以 schema 为准。
- 若窗口由 Rust 动态创建，label 必须与 capability 一致。
- 多 WebView 场景可用 `webviews` 精确匹配。
- `remote.urls` 用于允许远程页面；本地内容默认被信任。

## 三、权限分层写法

### 3.1 只给默认集

```json
"permissions": ["core:default", "dialog:default"]
```

适合快速原型；仍需检查默认集是否包含你要的命令。

### 3.2 单命令

```json
"permissions": [
  "core:default",
  "fs:allow-read-text-file",
  "fs:allow-write-text-file"
]
```

### 3.3 带 scope

```json
"permissions": [
  "core:default",
  {
    "identifier": "fs:allow-read-text-file",
    "allow": [{ "path": "$APPCONFIG/**" }]
  },
  {
    "identifier": "fs:allow-write-text-file",
    "allow": [{ "path": "$APPCONFIG/**" }]
  }
]
```

### 3.4 自定义权限集合

应用级 `src-tauri/permissions/*.toml`：

```toml
[[permission]]
identifier = "allow-app-config"
description = "只允许读写应用配置目录"
permissions = [
  "fs:allow-read-text-file",
  "fs:allow-write-text-file"
]
```

然后在 capability 中引用 `allow-app-config`。自定义权限适合把一组常用能力打包，减少重复。

## 四、Core 权限

Tauri 2 的 core 权限覆盖窗口、WebView、事件、路径、菜单、托盘等。常见前缀：

| 前缀 | 范围 | 示例 |
|---|---|---|
| `core:default` | 核心默认集 | 基础 IPC、部分事件 |
| `core:window:allow-*` | 窗口操作 | `core:window:allow-set-title`、`allow-close` |
| `core:webview:allow-*` | WebView 操作 | `core:webview:allow-create-webview-window` |
| `core:event:allow-*` | 事件 | `core:event:allow-listen`、`allow-emit` |
| `core:path:allow-*` | 路径解析 | `core:path:allow-resolve-directory` |
| `core:menu:allow-*` | 菜单 | `core:menu:allow-new` |
| `core:tray:allow-*` | 托盘 | `core:tray:allow-new` |

具体名称以 `src-tauri/gen/schemas/desktop-schema.json` 为准。前端报"窗口 API 不可用"时，往往只加了 `core:default`，缺少对应的 `core:window:allow-*`。

## 五、插件权限

每个官方插件都提供 `<plugin>:default` 和细粒度权限。例如：

- `fs:default`、`fs:allow-read-text-file`、`fs:allow-write-text-file`、`fs:allow-mkdir` 等。
- `dialog:default`、`dialog:allow-open`、`dialog:allow-save`、`dialog:allow-message`。
- `shell:default`、`shell:allow-execute`、`shell:allow-spawn`、`shell:allow-open`。
- `http:default`、`http:allow-fetch`。
- `notification:default`、`notification:allow-notify`。
- `clipboard-manager:default`、`clipboard-manager:allow-read-text`、`allow-write-text`。
- `sql:default`、`sql:allow-execute`、`sql:allow-select`（版本差异，按 schema）。

`pnpm tauri add` 通常会加入默认权限；生产前应手动收紧到实际需要的命令与 scope。

## 六、CSP 深入

### 6.1 常用指令

| 指令 | 作用 | 建议 |
|---|---|---|
| `default-src` | 兜底 | `'self'` |
| `script-src` | 脚本 | `'self'`；避免 `'unsafe-eval'` |
| `style-src` | 样式 | `'self' 'unsafe-inline'`（UI 库常见需要） |
| `img-src` | 图片 | `'self' asset: http://asset.localhost data:` |
| `connect-src` | 网络 | `ipc: http://ipc.localhost` + 允许的 API |
| `font-src` | 字体 | `'self'` 或本地资源协议 |
| `frame-src` | iframe | 尽量 `'none'` |

### 6.2 开发与生产

```json
{
  "app": {
    "security": {
      "csp": "default-src 'self'; connect-src ipc: http://ipc.localhost",
      "devCsp": "default-src 'self' 'unsafe-inline' 'unsafe-eval'; connect-src ipc: http://ipc.localhost http://localhost:1420 ws://localhost:1420"
    }
  }
}
```

开发期 HMR 需要 WebSocket 与内联脚本；生产环境应收紧。不要为了省事把 `devCsp` 的宽松值带到生产。

### 6.3 资源协议

需要在前端直接加载本地图片/文件时：

```json
{
  "app": {
    "security": {
      "assetProtocol": {
        "enable": true,
        "scope": ["$APPDATA/assets/**"]
      },
      "csp": "default-src 'self'; img-src 'self' asset: http://asset.localhost"
    }
  }
}
```

前端使用 `convertFileSrc(path)`（`@tauri-apps/api/core`）把本地路径转成可加载 URL。

## 七、远程内容隔离

不推荐把远程站点直接加载到拥有本地权限的窗口。若必须：

```json
{
  "identifier": "remote-readonly",
  "windows": ["remote"],
  "permissions": ["core:default"],
  "remote": {
    "urls": ["https://trusted.example.com/*"]
  }
}
```

进一步措施：

- 独立窗口，不授予 fs/shell/sql 等敏感权限。
- 关闭 `withGlobalTauri`，避免暴露全局 API。
- 使用 CSP 限制远程页面可加载的资源。
- 远程页面与本地页面之间不要共享同一个 capability。

## 八、常见安全反模式

| 反模式 | 风险 |
|---|---|
| `fs:default` + `$HOME/**` | 任意文件读写 |
| `shell:allow-execute` + 任意 cmd | 命令注入、任意程序执行 |
| `http:default` + `*` | 数据外泄、绕过网络策略 |
| 前端拼接 SQL 并交给 `sql` 插件 | SQL 注入 |
| 把管理 API 密钥写入 `.env` 并在前端读取 | 密钥泄露 |
| 用 `innerHTML` 渲染 Markdown/日志 | XSS |
| 远程页面授予本地权限 | 远程内容可操作用户文件 |

## 九、验证清单

1. capability 文件是否能解释每条权限的用途？
2. 是否存在可以删除的 `default` 权限集？
3. 每个 scope 是否限定到最小路径/域名/命令？
4. 生产 CSP 是否包含 `'unsafe-eval'`？如果包含，为什么？
5. 是否存在远程内容窗口与本地能力窗口共用 capability？
6. 敏感数据是否只存在 Rust 端或系统凭据库？
7. 新增插件后是否复查了自动加入的权限？
