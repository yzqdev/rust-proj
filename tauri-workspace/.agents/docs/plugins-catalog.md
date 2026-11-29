# Tauri 2 官方插件清单

本文件只列 Tauri 官方 `plugins-workspace` 中维护的插件，以及少数需要特别说明的生态插件。插件版本随 Tauri 2.x 发布，具体版本以 `pnpm tauri add` 或 `cargo add` 安装结果为准。

> 通用前提：插件通常需要在 Rust 端初始化（`src-tauri/src/lib.rs` 加入 `plugin(...)`），并在 `src-tauri/capabilities/*.json` 中声明权限。`pnpm tauri add <name>` 会自动完成大部分步骤，但仍需检查初始化与权限。

## 一、桌面端常用插件

| 插件 | Crate / npm 包 | 主要用途 | 默认权限 | 说明 |
|---|---|---|---|---|
| `fs` | `tauri-plugin-fs` / `@tauri-apps/plugin-fs` | 读写文件、目录、元数据 | `fs:default` | 必须配合路径作用域；不要开放全盘 |
| `dialog` | `tauri-plugin-dialog` / `@tauri-apps/plugin-dialog` | 打开/保存文件对话框、消息框 | `dialog:default` | 用户选择后的路径仍需 fs 权限才能读写 |
| `opener` | `tauri-plugin-opener` / `@tauri-apps/plugin-opener` | 用系统默认程序打开 URL/文件 | `opener:default` | Tauri 2 推荐用它替代 shell 的 `open` |
| `shell` | `tauri-plugin-shell` / `@tauri-apps/plugin-shell` | 执行外部命令、sidecar | `shell:default` | 执行命令需额外作用域；高风险，慎用 |
| `http` | `tauri-plugin-http` / `@tauri-apps/plugin-http` | 绕过 WebView CORS 的 HTTP 请求 | `http:default` | 需配置 URL 作用域；不要当作无限制代理 |
| `notification` | `tauri-plugin-notification` / `@tauri-apps/plugin-notification` | 系统通知 | `notification:default` | Windows/macOS/Linux 行为有差异 |
| `clipboard-manager` | `tauri-plugin-clipboard-manager` / `@tauri-apps/plugin-clipboard-manager` | 读写剪贴板 | `clipboard-manager:default` | 适合复制路径、文本、图片 |
| `os` | `tauri-plugin-os` / `@tauri-apps/plugin-os` | 平台、架构、版本、主机名 | `os:default` | 前端做平台分支时常用 |
| `process` | `tauri-plugin-process` / `@tauri-apps/plugin-process` | 重启、退出应用 | `process:default` | 更新后重启常用 |
| `updater` | `tauri-plugin-updater` / `@tauri-apps/plugin-updater` | 自动更新 | `updater:default` | 需要签名密钥与更新端点 |
| `autostart` | `tauri-plugin-autostart` / `@tauri-apps/plugin-autostart` | 开机启动 | `autostart:default` | Windows 写注册表启动项；Linux 写 desktop entry |
| `store` | `tauri-plugin-store` / `@tauri-apps/plugin-store` | 键值配置持久化（JSON） | `store:default` | 适合用户设置，不适合大量业务数据 |
| `log` | `tauri-plugin-log` / `@tauri-apps/plugin-log` | Rust 与前端日志、文件日志 | `log:default` | 前端 `attachConsole()` 需要权限 |
| `global-shortcut` | `tauri-plugin-global-shortcut` / `@tauri-apps/plugin-global-shortcut` | 全局快捷键 | `global-shortcut:default` | 快捷键冲突需处理注册失败 |
| `window-state` | `tauri-plugin-window-state` / 无前端 API | 保存/恢复窗口尺寸、位置、最大化状态 | `window-state:default` | 主要在 Rust 端 `Builder` 初始化 |
| `deep-link` | `tauri-plugin-deep-link` / `@tauri-apps/plugin-deep-link` | 自定义 URL 协议唤起 | `deep-link:default` | 桌面端需在 `plugins.deep-link.desktop.schemes` 配置 |
| `single-instance` | `tauri-plugin-single-instance` / 无前端 API | 保证单实例运行 | 无前端权限 | 纯 Rust 插件，需在 Builder 早期注册 |
| `sql` | `tauri-plugin-sql` / `@tauri-apps/plugin-sql` | 前端直接访问 SQLite/MySQL/PostgreSQL | `sql:default` | 方便但把 SQL 暴露给前端，复杂业务优先后端 SQLx |
| `stronghold` | `tauri-plugin-stronghold` / `@tauri-apps/plugin-stronghold` | 加密密钥/敏感数据存储 | `stronghold:default` | 需要密码与客户端初始化，注意数据恢复 |
| `positioner` | `tauri-plugin-positioner` / `@tauri-apps/plugin-positioner` | 窗口相对托盘/屏幕定位 | `positioner:default` | 托盘弹窗定位常用 |
| `websocket` | `tauri-plugin-websocket` / `@tauri-apps/plugin-websocket` | WebSocket 客户端 | `websocket:default` | 浏览器 WebSocket 已可用时不必引入 |
| `upload` | `tauri-plugin-upload` / `@tauri-apps/plugin-upload` | 带进度的文件上传 | `upload:default` | 简单上传也可用 `http` + `fetch` |
| `geolocation` | `tauri-plugin-geolocation` / `@tauri-apps/plugin-geolocation` | 定位 | `geolocation:default` | 桌面端与移动端能力不同 |

## 二、移动端插件

| 插件 | 用途 | 说明 |
|---|---|---|
| `barcode-scanner` | 摄像头扫码 | 仅移动端；需要相机权限配置 |
| `haptics` | 触觉反馈 | 仅移动端 |
| `nfc` | NFC 读写 | 仅移动端，平台能力差异大 |

这些插件在桌面端没有实际功能，不要为纯桌面应用引入。

## 三、按场景选择

| 需求 | 推荐 | 不建议 |
|---|---|---|
| 打开一个网址或本地文件 | `opener` | 用 `shell` 执行 `start`/`open`/`xdg-open` |
| 让用户选择文件后读取 | `dialog` + `fs`（限定 scope） | 前端硬编码路径 |
| 保存用户设置 | `store` | 自己读写 JSON 到任意路径 |
| 本地业务数据 | `sqlx` 或 `rusqlite`（Rust 端） | 全部用 `sql` 插件把 SQL 放前端 |
| 敏感令牌 | OS 凭据库（`keyring`）或 `stronghold` | 明文写入 `store` |
| 下载/上传进度 | `Channel` 或 `http` + 事件 | 轮询全局变量 |
| 单实例 | `single-instance` | 自己写文件锁 |
| 窗口位置记忆 | `window-state` | 每次启动手写配置 |

## 四、插件安装与检查清单

```powershell
# 以 fs 为例，在项目根执行
pnpm tauri add fs
```

安装后检查：

1. `src-tauri/Cargo.toml` 出现 `tauri-plugin-fs = "2"`。
2. `package.json` 出现 `@tauri-apps/plugin-fs`。
3. `src-tauri/src/lib.rs` 出现 `tauri_plugin_fs::init()`。
4. `src-tauri/capabilities/default.json` 出现 `fs:default` 或更细权限。
5. 前端 import 路径为 `@tauri-apps/plugin-fs`，不是 `@tauri-apps/api/fs`（后者是 v1 写法）。

## 五、版本与状态说明

- 插件主版本与 Tauri 主版本对齐：Tauri 2 对应 `tauri-plugin-*` 2.x，npm 包 `@tauri-apps/plugin-*` 2.x。混用 1.x 插件会导致编译或运行时错误。
- 官方插件仓库：https://github.com/tauri-apps/plugins-workspace 。插件是否仍在维护、是否被标记 deprecated，以仓库 README 与 releases 为准。
- `tauri-plugin-shell` 的 `open` 能力在 Tauri 2 中由 `tauri-plugin-opener` 承担；新项目优先使用 `opener`。
- 生态中存在名称相似的第三方插件，不要默认它们属于官方；引入前检查发布者、仓库地址与最近提交时间。
- 插件权限标识符会被生成为 `src-tauri/gen/schemas/` 中的 schema，遇到不确定的权限名时直接查看生成文件，不要猜测。
