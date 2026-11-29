---
name: tauri-security
description: Tauri 2 安全模型：ACL、Capabilities、Permissions、Scopes、CSP、远程内容隔离与最小权限。当需要配置权限、排查 "not allowed"、收紧文件/HTTP/Shell 访问范围、设计安全边界时使用。
---

# 权限与安全

## Overview

Tauri 2 的安全模型由三层组成：

```text
Capability（哪个窗口/远程来源）
    └── Permission（允许哪些命令）
            └── Scope（命令能作用于哪些路径/URL/参数）
```

默认情况下，前端能调用的能力非常有限。任何"前后端都正常但调用失败"的问题，先怀疑权限，而不是 API 用法。

## ACL 基本概念

| 概念 | 含义 | 例子 |
|---|---|---|
| Permission | 一条可授予的能力 | `fs:allow-read-text-file` |
| Permission set | 一组权限的集合 | `fs:default`、`core:default` |
| Scope | 权限的适用范围 | 路径、URL、shell 命令 |
| Capability | 把权限授予哪些窗口/远程页面 | `windows: ["main"]` |
| Identifier | capability 的唯一名字 | `"default"`、`"main-window"` |

权限标识符由 core 与插件生成，放在 `src-tauri/gen/schemas/` 中。**不要凭记忆写权限名**，以生成文件为准。

## Capability 文件

```json
{
  "$schema": "../gen/schemas/desktop-schema.json",
  "identifier": "default",
  "description": "主窗口默认权限",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "opener:default",
    "dialog:default",
    {
      "identifier": "fs:allow-read-text-file",
      "allow": [{ "path": "$APPDATA/config/**" }]
    }
  ]
}
```

字段说明见 `../../docs/config-reference.md`。几个关键点：

- `windows` 匹配窗口 `label`，不是标题；新建窗口如果不在列表中，就没有这些权限。
- `platforms` 可限制只在某些平台生效。
- `remote.urls` 才会让远程页面获得权限；默认只信任本地内容。
- 多个 capability 会合并；权限是并集，不会因为另一个文件没写而被收回。

## 最小权限

按"命令 + 范围"两级收紧：

| 场景 | 不推荐 | 推荐 |
|---|---|---|
| 读用户配置 | `fs:default` + `$HOME/**` | `fs:allow-read-text-file` + `$APPCONFIG/**` |
| 打开网址 | shell 执行 `start`/`open` | `opener:allow-open-url` + 域名白名单 |
| HTTP | `http:default` 无 scope | `http:default` + 具体 API 域名 |
| 执行外部程序 | `shell:default` + 任意命令 | `shell:allow-execute` + 明确程序与参数 |
| 数据库 | 前端直接执行任意 SQL | 后端 SQLx + 固定命令 |

硬性约束：**不要把 `fs`、`shell`、`http` 开放到无限制范围**，尤其是会处理用户输入或远程内容的页面。桌面应用拥有用户权限，一次 XSS 可能变成任意文件读写。

## Scope 写法

路径变量：

```json
{
  "identifier": "fs:allow-write-text-file",
  "allow": [
    { "path": "$APPDATA/**" },
    { "path": "$APPLOCALDATA/logs/*.log" }
  ]
}
```

常用变量：`$APPDATA`、`$APPCONFIG`、`$APPLOCALDATA`、`$APPCACHE`、`$RESOURCE`、`$TEMP`、`$HOME`、`$DESKTOP`、`$DOCUMENT`、`$DOWNLOAD`。

HTTP：

```json
{
  "identifier": "http:default",
  "allow": [{ "url": "https://api.example.com/*" }],
  "deny": [{ "url": "https://api.example.com/admin/*" }]
}
```

Shell：

```json
{
  "identifier": "shell:allow-execute",
  "allow": [
    { "name": "ffmpeg", "cmd": "ffmpeg", "args": ["-i", "-", "-f", "mp3", "-"] }
  ]
}
```

具体字段以插件权限 schema 为准；不同插件对 scope 的支持不同。

## CSP

CSP 是最后一道前端防线。生产环境应设置：

```json
{
  "app": {
    "security": {
      "csp": "default-src 'self'; img-src 'self' asset: http://asset.localhost data:; style-src 'self' 'unsafe-inline'; connect-src ipc: http://ipc.localhost https://api.example.com"
    }
  }
}
```

说明：

- `ipc:` 与 `http://ipc.localhost` 是 Tauri IPC 需要的；不要手动删掉。
- 使用本地文件协议时，需要 `asset:` / `http://asset.localhost` 并开启 `assetProtocol`。
- `'unsafe-inline'` 会削弱样式防护；能避免就避免。
- 开发环境可单独设置 `devCsp`，不要为了开发方便在生产放开。
- 不要开启 `dangerousDisableAssetCspModification`，除非完全理解后果。

## 外部内容与 XSS

桌面应用常见的风险来源：

1. 渲染远程 HTML/Markdown 未清洗。
2. 直接 `innerHTML` 拼接用户输入。
3. 打开不受信任的 URL 并在应用内 WebView 加载。
4. 把 API Key 写进前端包。
5. 通过命令把任意路径/命令暴露给前端。

建议：

- 远程内容用系统浏览器打开（`opener`），不要加载进拥有权限的本地窗口。
- 必须内嵌远程页面时，使用独立窗口 + 最小 capability + 无本地 API 权限，并配置 `remote.urls`。
- Markdown 使用 `markdown-it` 等库时开启 HTML 转义，或用 DOMPurify 清洗。
- 密钥只放 Rust 端或系统凭据库，不进前端。
- 文件操作统一经过 Rust 命令，前端只传业务参数，不传任意绝对路径。

## Rust 后端安全边界

- 命令参数一律视为不可信输入：校验路径、URL、大小、数量。
- 不要用 `Command::new(user_input)` 直接执行；用固定程序 + 参数数组。
- 路径拼接后做规范化，防止 `..` 穿越。
- 下载/解压时限制目标目录与文件数量，防止 zip slip。
- 日志中脱敏令牌、密码、完整用户路径。

## 排查权限问题

```text
前端报错
  → 记录完整错误文本
  → 确定是 core 还是某个插件
  → 打开 src-tauri/gen/schemas/desktop-schema.json 搜索对应命令
  → 找到权限标识符（或 permission set）
  → 检查 capability 的 windows 是否匹配
  → 检查 permissions 是否包含该标识符
  → 检查 scope 是否覆盖实际路径/URL
  → 重新构建后重试
```

常见误区：

- 只改 `capabilities` 没重新构建，权限 schema 未刷新。
- 窗口 label 写错（`main` vs `Main`）。
- 用 `fs:default` 但仍被 scope 拦住——default 不等于无限制。
- 远程页面没有 `remote.urls`，却期望拥有本地权限。

## References

- ACL、scope、CSP、远程内容的详细配置：`references/capabilities-and-csp.md`
- 配置字段：`../../docs/config-reference.md`
- 插件权限：`../../docs/plugins-catalog.md`
- 排查索引：`../../docs/troubleshooting.md`
- 官方安全文档：https://v2.tauri.app/security/
