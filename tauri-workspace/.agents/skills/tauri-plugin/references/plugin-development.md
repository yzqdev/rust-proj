# 自定义 Tauri 2 插件开发

## 一、脚手架

官方插件模板（以实际可用命令为准）：

```powershell
pnpm create tauri-plugin
```

也可以从官方插件仓库复制一个简单插件（如 `tauri-plugin-positioner`）作为起点。生成后目录大致为：

```text
tauri-plugin-demo/
├── Cargo.toml
├── build.rs
├── src/
│   ├── lib.rs
│   ├── commands.rs
│   ├── desktop.rs
│   ├── mobile.rs
│   ├── error.rs
│   └── models.rs
├── guest-js/
│   ├── index.ts
│   └── tsconfig.json
├── permissions/
│   ├── default.toml
│   └── allow-*.toml
├── package.json
├── api-iife.js
└── examples/
```

## 二、Cargo.toml 与 build.rs

```toml
[package]
name = "tauri-plugin-demo"
version = "0.1.0"
edition = "2021"

[dependencies]
tauri = { version = "2", features = [] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"

[build-dependencies]
tauri-plugin = { version = "2", features = ["build"] }
```

```rust
// build.rs
const COMMANDS: &[&str] = &["ping", "get_status"];

fn main() {
    tauri_plugin::Builder::new(COMMANDS)
        .android_path("android")
        .ios_path("ios")
        .build();
}
```

`build.rs` 会根据命令列表生成权限 schema 与移动端绑定信息；新增命令后要同步更新 `COMMANDS`。

## 三、插件入口

```rust
// src/lib.rs
use tauri::plugin::{Builder, TauriPlugin};
use tauri::Runtime;

mod commands;
mod desktop;
mod error;
mod mobile;
mod models;

pub use error::{Error, Result};
pub use models::*;

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("demo")
        .invoke_handler(tauri::generate_handler![
            commands::ping,
            commands::get_status,
        ])
        .setup(|app, api| {
            #[cfg(desktop)]
            {
                let handle = desktop::init(app, api)?;
                app.manage(handle);
            }
            #[cfg(mobile)]
            {
                let handle = mobile::init(app, api)?;
                app.manage(handle);
            }
            Ok(())
        })
        .build()
}
```

插件名 `demo` 决定了：

- 前端 invoke 的内部命令名为 `plugin:demo|ping`。
- 权限标识符前缀为 `demo:`（例如 `demo:allow-ping`）。

## 四、命令与状态

```rust
// src/commands.rs
use tauri::{AppHandle, Runtime};
use crate::models::Status;
use crate::Result;

#[tauri::command]
pub(crate) async fn ping<R: Runtime>(message: String) -> Result<String> {
    Ok(format!("pong: {message}"))
}

#[tauri::command]
pub(crate) fn get_status<R: Runtime>(app: AppHandle<R>) -> Result<Status> {
    let state = app.state::<crate::desktop::DemoState>();
    Ok(state.snapshot())
}
```

插件状态用 `app.manage` 管理，不要依赖应用层的 `AppState`，保持插件可独立复用。

桌面实现：

```rust
// src/desktop.rs
use std::sync::Mutex;
use tauri::{plugin::PluginApi, AppHandle, Runtime};
use crate::models::Status;

pub struct DemoState(Mutex<Status>);

impl DemoState {
    pub fn snapshot(&self) -> Status {
        self.0.lock().expect("lock poisoned").clone()
    }
}

pub fn init<R: Runtime, C: serde::de::DeserializeOwned>(
    _app: &AppHandle<R>,
    _api: PluginApi<R, C>,
) -> crate::Result<DemoState> {
    Ok(DemoState(Mutex::new(Status::default())))
}
```

移动端：

```rust
// src/mobile.rs
use tauri::{plugin::PluginApi, AppHandle, Runtime};
use crate::models::Status;

pub struct DemoState;

pub fn init<R: Runtime, C: serde::de::DeserializeOwned>(
    app: &AppHandle<R>,
    api: PluginApi<R, C>,
) -> crate::Result<DemoState> {
    let handle = api.register_android_plugin("com.example.demo", "DemoPlugin")?;
    app.manage(handle);
    Ok(DemoState)
}
```

移动端还需要 Kotlin/Swift 侧实现，具体以插件模板生成结果和官方移动插件文档为准。纯桌面插件可以只保留 `desktop.rs`，但 `cfg` 隔离要正确。

## 五、错误类型

```rust
// src/error.rs
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("tauri: {0}")]
    Tauri(#[from] tauri::Error),
    #[error("plugin: {0}")]
    Plugin(String),
}

impl serde::Serialize for Error {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;
```

## 六、前端 TypeScript API

```ts
// guest-js/index.ts
import { invoke } from "@tauri-apps/api/core";

export interface Status {
  enabled: boolean;
  version: string;
}

export async function ping(message: string): Promise<string> {
  return invoke<string>("plugin:demo|ping", { message });
}

export async function getStatus(): Promise<Status> {
  return invoke<Status>("plugin:demo|get_status");
}

/** 可选：插件安装时调用的初始化函数 */
export async function init(): Promise<void> {
  return invoke("plugin:demo|init");
}
```

`package.json` 需要声明包名、module/main、types、构建脚本。`api-iife.js` 是给不使用打包器的页面（`withGlobalTauri`）用的 IIFE 产物，通常由插件模板脚本生成：

```json
{
  "name": "tauri-plugin-demo-api",
  "version": "0.1.0",
  "type": "module",
  "main": "./dist-js/index.js",
  "module": "./dist-js/index.js",
  "types": "./dist-js/index.d.ts",
  "exports": {
    ".": {
      "types": "./dist-js/index.d.ts",
      "import": "./dist-js/index.js"
    }
  },
  "scripts": {
    "build": "tsc && vite build"
  }
}
```

实际字段以模板为准；重点是：应用侧 `import` 的入口与 `types` 必须指向真实构建产物。

## 七、权限文件

插件权限由 `permissions/*.toml` 定义。最简单的两个文件：

```toml
# permissions/default.toml
[default]
description = "Default permissions for the demo plugin"
permissions = ["allow-ping", "allow-get-status"]
```

```toml
# permissions/allow-ping.toml
[[permission]]
identifier = "allow-ping"
description = "允许调用 ping"
commands.allow = ["ping"]
```

```toml
# permissions/allow-get-status.toml
[[permission]]
identifier = "allow-get-status"
description = "允许读取插件状态"
commands.allow = ["get_status"]
```

应用侧 capability：

```json
{
  "$schema": "../gen/schemas/desktop-schema.json",
  "identifier": "default",
  "windows": ["main"],
  "permissions": ["core:default", "demo:default"]
}
```

需要限制作用域时，在权限对象中写 `allow`/`deny`。作用域字段由插件权限定义决定（如路径、URL），不是所有插件都支持任意 scope。

## 八、注册与本地联调

应用侧：

```rust
tauri::Builder::default()
    .plugin(tauri_plugin_demo::init())
```

```toml
# src-tauri/Cargo.toml
tauri-plugin-demo = { path = "../tauri-plugin-demo" }
```

前端联调两种方式：

1. 插件构建出 `dist-js` 后，以 `file:` 依赖安装。
2. 在 Vite 中把包名 alias 到 `guest-js/index.ts`，改 TS 立即生效（生产前改回正式包）。

```ts
// vite.config.ts
resolve: {
  alias: {
    "tauri-plugin-demo-api": path.resolve(__dirname, "../tauri-plugin-demo/guest-js/index.ts"),
  },
},
```

## 九、常见问题

| 现象 | 原因 | 处理 |
|---|---|---|
| 前端 invoke 报命令不存在 | 命令未加入 `generate_handler!`，或 `build.rs` 的 `COMMANDS` 未更新 | 两处同步 |
| 权限被拒绝 | 未声明 `demo:allow-xxx`，或 capability 未覆盖窗口 | 检查 capability 与 `gen/schemas` |
| 插件初始化 panic | 同名插件重复初始化、状态类型冲突 | 检查 `Builder::plugin` 是否重复 |
| 前端包导入失败 | `package.json` 的 `main`/`types` 指向不存在的 `dist-js` | 先构建插件前端产物 |
| 移动端编译失败 | 桌面代码未 `cfg` 隔离，或缺少 Android/iOS 工程 | 用 `#[cfg(desktop)]` 分离 |
| 权限 schema 不更新 | `build.rs` 未重跑 | 修改后重新 `cargo build` |

## 十、发布检查

1. `cargo test`、`cargo clippy -- -D warnings`、`cargo fmt --check`。
2. 插件 crate 可被空项目以路径依赖编译。
3. 权限文件覆盖所有公开命令。
4. README 写明安装、初始化、权限、前端 API。
5. 版本与 Tauri 2.x 对齐；发布到 crates.io / npm 时检查包名与许可证。
