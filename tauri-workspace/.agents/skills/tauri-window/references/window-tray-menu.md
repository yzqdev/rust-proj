# 窗口、托盘、菜单与系统集成代码

## 一、窗口生命周期

```rust
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

pub fn create_main_window(app: &tauri::AppHandle) -> tauri::Result<()> {
    WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("My App")
        .inner_size(1200.0, 800.0)
        .min_inner_size(900.0, 600.0)
        .center()
        .visible(false)
        .build()?;
    Ok(())
}
```

前端在应用就绪后显示窗口：

```ts
import { getCurrentWindow } from "@tauri-apps/api/window";

await getCurrentWindow().show();
```

关闭拦截：

```rust
use tauri::WindowEvent;

window.on_window_event(|event| {
    if let WindowEvent::CloseRequested { api, .. } = event {
        api.prevent_close();
        // 选择隐藏而不是销毁
        let _ = window.hide();
    }
});
```

注意：`prevent_close` 后窗口不会关闭；如果需要真正退出，调用 `app.exit(0)`。

## 二、窗口属性操作

```rust
window.set_title("新标题")?;
window.set_size(tauri::LogicalSize::new(1000.0, 700.0))?;
window.set_position(tauri::LogicalPosition::new(100.0, 100.0))?;
window.set_always_on_top(true)?;
window.set_fullscreen(true)?;
window.set_decorations(false)?;
window.set_resizable(false)?;
window.set_skip_taskbar(true)?;
window.show()?;
window.hide()?;
window.close()?;
```

前端对应 `getCurrentWindow()` 的方法；权限见 `core:window:allow-*`。

## 三、多窗口管理

```rust
#[tauri::command]
pub fn list_windows(app: tauri::AppHandle) -> Vec<String> {
    app.webview_windows().keys().cloned().collect()
}

#[tauri::command]
pub fn focus_window(app: tauri::AppHandle, label: String) -> Result<(), String> {
    let window = app
        .get_webview_window(&label)
        .ok_or_else(|| format!("窗口不存在: {label}"))?;
    window.show().map_err(|e| e.to_string())?;
    window.set_focus().map_err(|e| e.to_string())?;
    Ok(())
}
```

窗口间通信：

```rust
use tauri::Emitter;

app.emit_to("settings", "config-changed", &config)?;
```

或者广播 `app.emit(...)`，由各窗口自行过滤。

## 四、自定义标题栏

配置：

```json
{
  "label": "main",
  "decorations": false,
  "transparent": false,
  "shadow": true
}
```

前端（Vue 示例）：

```vue
<template>
  <div class="titlebar" data-tauri-drag-region>
    <div class="title">My App</div>
    <div class="actions" @mousedown.stop>
      <button @click="minimize">—</button>
      <button @click="toggleMax">□</button>
      <button @click="close">×</button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { getCurrentWindow } from "@tauri-apps/api/window";

const win = getCurrentWindow();
const minimize = () => win.minimize();
const toggleMax = () => win.toggleMaximize();
const close = () => win.close();
</script>

<style scoped>
.titlebar {
  height: 36px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  user-select: none;
}
</style>
```

要点：

- `data-tauri-drag-region` 只让该区域可拖动；按钮区域用 `@mousedown.stop` 阻止拖动。
- 双击拖动区域最大化需要自己实现（调用 `toggleMaximize`）。
- Windows 上无边框窗口仍可调整大小；如遇边缘拖拽问题，检查 `decorations` 与自定义实现冲突。
- macOS 使用 `titleBarStyle: "Overlay"` + `hiddenTitle` 可以保留红绿灯按钮，需要按平台区分布局。

## 五、托盘常驻

`Cargo.toml`：

```toml
tauri = { version = "2", features = ["tray-icon"] }
```

`lib.rs`：

```rust
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Manager, WindowEvent};

pub fn setup_tray(app: &tauri::AppHandle) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "显示主窗口", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &quit])?;

    TrayIconBuilder::new()
        .icon(app.default_window_icon().unwrap().clone())
        .tooltip("My App")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
        })
        .build(app)?;

    if let Some(window) = app.get_webview_window("main") {
        window.on_window_event(|event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        });
    }

    Ok(())
}
```

托盘常驻时，退出路径必须明确：菜单"退出"调用 `app.exit(0)`；`RunEvent::ExitRequested` 中可 `prevent_exit` 防止误退。

## 六、菜单

```rust
use tauri::menu::{MenuBuilder, MenuItemBuilder, SubmenuBuilder};

pub fn setup_menu(app: &tauri::AppHandle) -> tauri::Result<()> {
    let new_file = MenuItemBuilder::with_id("new", "新建")
        .accelerator("CmdOrCtrl+N")
        .build(app)?;
    let quit = MenuItemBuilder::with_id("quit", "退出")
        .accelerator("CmdOrCtrl+Q")
        .build(app)?;

    let file = SubmenuBuilder::new(app, "文件")
        .item(&new_file)
        .separator()
        .item(&quit)
        .build()?;

    let menu = MenuBuilder::new(app).item(&file).build()?;
    app.set_menu(menu)?;
    Ok(())
}
```

菜单事件：

```rust
app.on_menu_event(|app, event| match event.id().as_ref() {
    "new" => { /* 通知前端或直接开窗 */ }
    "quit" => app.exit(0),
    _ => {}
});
```

上下文菜单（右键）：

```rust
use tauri::menu::{Menu, MenuItem};

let copy = MenuItem::with_id(app, "copy", "复制", true, None::<&str>)?;
let menu = Menu::with_items(app, &[&copy])?;
menu.popup(window)?;
```

## 七、全局快捷键

```rust
use tauri_plugin_global_shortcut::{
    Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState,
};

let shortcut = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyK);

tauri::Builder::default()
    .plugin(
        tauri_plugin_global_shortcut::Builder::new()
            .with_handler(move |app, sc, event| {
                if sc == &shortcut && event.state() == ShortcutState::Pressed {
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
            })
            .build(),
    )
    .setup(move |app| {
        app.global_shortcut().register(shortcut.clone())?;
        Ok(())
    })
```

前端：

```ts
import { register, unregister } from "@tauri-apps/plugin-global-shortcut";

await register("CommandOrControl+Shift+K", (event) => {
  if (event.state === "Pressed") console.log("pressed");
});
```

注意：

- 快捷键可能被系统或其他应用占用，注册失败要提示用户而不是静默。
- macOS 的 `CommandOrControl` 解析为 Command；Windows/Linux 解析为 Ctrl。
- 全局快捷键需要权限，前端注册与 Rust 注册都需要对应 allow。

## 八、单实例

```rust
tauri::Builder::default()
    .plugin(tauri_plugin_single_instance::init(|app, argv, cwd| {
        // 第二个实例启动时执行：聚焦已有窗口 / 处理命令行参数
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.show();
            let _ = window.set_focus();
        }
        tracing::info!(?argv, ?cwd, "second instance launched");
    }))
```

建议作为第一个注册的插件，避免第二个实例完成大量初始化后才退出。深链接/文件关联的启动参数也在这里处理；需要把参数转成事件发给前端。

## 九、开机启动

```rust
use tauri_plugin_autostart::MacosLauncher;

tauri::Builder::default()
    .plugin(tauri_plugin_autostart::init(
        MacosLauncher::LaunchAgent,
        Some(vec!["--minimized"]),
    ))
```

前端：

```ts
import { enable, disable, isEnabled } from "@tauri-apps/plugin-autostart";

if (!(await isEnabled())) await enable();
```

开机启动参数（如 `--minimized`）需要在应用启动时解析，决定是否隐藏主窗口。

## 十、深链接与文件关联

深链接配置：

```json
{
  "plugins": {
    "deep-link": {
      "desktop": { "schemes": ["myapp"] }
    }
  }
}
```

Rust 注册：

```rust
use tauri_plugin_deep_link::DeepLinkExt;

tauri::Builder::default()
    .plugin(tauri_plugin_deep_link::init())
    .setup(|app| {
        #[cfg(any(windows, target_os = "linux"))]
        app.deep_link().register_all()?;
        Ok(())
    })
```

前端：

```ts
import { onOpenUrl } from "@tauri-apps/plugin-deep-link";
await onOpenUrl((urls) => console.log(urls));
```

文件关联（配置字段以 schema 为准）：

```json
{
  "bundle": {
    "fileAssociations": [
      {
        "ext": ["md", "markdown"],
        "name": "Markdown Document",
        "description": "Markdown 文档",
        "role": "Editor",
        "mimeType": "text/markdown"
      }
    ]
  }
}
```

运行后文件路径通过启动参数传入，需要在单实例回调或启动阶段解析并转成事件。

## 十一、多显示器与 DPI

```ts
const monitor = await appWindow.currentMonitor();
const scale = await appWindow.scaleFactor();
console.log(monitor?.size, scale);
```

```rust
let monitors = window.available_monitors()?;
let current = window.current_monitor()?;
```

实践：

- 保存窗口状态时记录逻辑坐标与显示器名称/尺寸，恢复时校验是否越界。
- 跨屏拖动时监听 `ScaleFactorChanged`，按新缩放调整 UI（尤其是 Canvas、图片）。
- 不要把物理像素写死到 CSS；使用逻辑像素与响应式布局。
