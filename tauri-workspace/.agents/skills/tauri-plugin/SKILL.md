---
name: tauri-plugin
description: Tauri 2 官方插件使用与自定义插件开发。当需要选择/安装插件、配置插件权限、排查插件不生效，或开发带前端 TypeScript API 的本地插件、定义插件权限与 ACL 时使用。
---

# 插件使用与开发

## Overview

Tauri 2 把大量能力拆成插件：文件、对话框、通知、数据库、更新等都不再内置核心。插件是一个独立 crate（通常还有配套 npm 包），通过 `Builder::plugin()` 注入应用，通过 ACL 权限控制前端能否调用。

插件使用与开发是两类工作：

- **使用者**：安装插件、初始化、声明权限、调用前端 API。
- **开发者**：定义插件命令、状态、权限、TypeScript API、构建产物与发布方式。

## 使用官方插件

以 `fs` 为例：

```powershell
pnpm tauri add fs
```

等价于手动：

```powershell
cargo add tauri-plugin-fs --manifest-path src-tauri/Cargo.toml
pnpm add @tauri-apps/plugin-fs
```

然后在 `src-tauri/src/lib.rs` 初始化：

```rust
tauri::Builder::default()
    .plugin(tauri_plugin_fs::init())
```

在 `src-tauri/capabilities/default.json` 声明权限：

```json
{
  "identifier": "default",
  "windows": ["main"],
  "permissions": ["core:default", "fs:default"]
}
```

前端：

```ts
import { readTextFile, BaseDirectory } from "@tauri-apps/plugin-fs";

const content = await readTextFile("settings.json", {
  baseDir: BaseDirectory.AppConfig,
});
```

完整插件清单、默认权限与选型建议见 `../../docs/plugins-catalog.md`。

## 插件生效的四个条件

插件不生效时，按顺序检查：

1. **依赖存在**：`src-tauri/Cargo.toml` 有插件 crate，`package.json` 有对应 JS 包。
2. **已初始化**：`lib.rs` 的 Builder 调用了 `plugin(...)`。部分插件需要自定义初始化（如 `single-instance` 需要闭包、`updater` 需要公钥）。
3. **权限已声明**：capability 的 `permissions` 包含 `插件名:default` 或更细权限，`windows` 覆盖当前窗口 label。
4. **前端 API 路径正确**：Tauri 2 是 `@tauri-apps/plugin-xxx`，不是 `@tauri-apps/api/xxx`。

## 权限与作用域

插件权限通常有三层：

| 层级 | 示例 | 说明 |
|---|---|---|
| 默认权限集 | `fs:default` | 插件定义的常用命令集合 |
| 单命令权限 | `fs:allow-read-text-file` | 只开放某个命令 |
| 作用域 | `{ "path": "$APPDATA/**" }` | 限制可访问的路径/URL/命令 |

```json
{
  "identifier": "main-capability",
  "windows": ["main"],
  "permissions": [
    "core:default",
    {
      "identifier": "fs:allow-read-text-file",
      "allow": [{ "path": "$APPDATA/config/**" }]
    }
  ]
}
```

权限最小化是默认做法：不要用 `fs:default` + 全盘路径图省事；`shell` 执行命令必须限定可执行文件与参数。

## 自定义插件

Tauri 插件的最小组成：

```text
tauri-plugin-demo/
├── Cargo.toml
├── build.rs
├── src/
│   ├── lib.rs
│   ├── commands.rs
│   ├── desktop.rs
│   ├── mobile.rs
│   └── error.rs
├── guest-js/
│   └── index.ts
├── permissions/
│   ├── default.toml
│   └── allow-ping.toml
├── package.json
├── api-iife.js        # 由 guest-js 构建生成
└── examples/
```

Rust 入口：

```rust
use tauri::plugin::{Builder, TauriPlugin};
use tauri::Runtime;

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("demo")
        .invoke_handler(tauri::generate_handler![commands::ping])
        .setup(|app, api| {
            #[cfg(desktop)]
            app.manage(desktop::init(app, api)?);
            #[cfg(mobile)]
            app.manage(mobile::init(app, api)?);
            Ok(())
        })
        .build()
}
```

前端 API：

```ts
// guest-js/index.ts
import { invoke } from "@tauri-apps/api/core";

export async function ping(message: string): Promise<string> {
  return invoke<string>("plugin:demo|ping", { message });
}
```

权限定义：

```toml
# permissions/default.toml
[default]
description = "Default permissions for the demo plugin"
permissions = ["allow-ping"]
```

```toml
# permissions/allow-ping.toml
[[permission]]
identifier = "allow-ping"
description = "允许调用 ping 命令"
commands.allow = ["ping"]
```

应用侧：

```json
{
  "identifier": "default",
  "windows": ["main"],
  "permissions": ["core:default", "demo:default"]
}
```

## 本地插件引用

工作区内开发插件时，用路径依赖：

```toml
# src-tauri/Cargo.toml
[dependencies]
tauri-plugin-demo = { path = "../tauri-plugin-demo" }
```

```json
// package.json
{
  "dependencies": {
    "tauri-plugin-demo-api": "file:../tauri-plugin-demo/guest-js"
  }
}
```

前端 import 的包名以插件 `package.json` 的 `name` 为准。插件修改后需要重新构建 `api-iife.js` 或让 Vite 直接引用 TS 源码（取决于插件模板配置）。

## 发布与维护

- 插件 crate 版本与 Tauri 主版本对齐（Tauri 2 → 插件 2.x）。
- 插件权限 schema 由 `build.rs` 生成，新增命令后必须补权限文件，否则前端调用会被拒绝。
- 插件要同时考虑桌面与移动：桌面代码放 `desktop.rs`，移动代码放 `mobile.rs`，公共逻辑放 `commands.rs`。
- 发布前在干净项目里按"依赖 + 初始化 + 权限"三步验证。

## References

- 自定义插件完整示例、ACL 文件细节、移动端注意事项：`references/plugin-development.md`
- 官方插件清单：`../../docs/plugins-catalog.md`
- 权限体系：`../tauri-security/SKILL.md`
- 官方插件仓库：https://github.com/tauri-apps/plugins-workspace
