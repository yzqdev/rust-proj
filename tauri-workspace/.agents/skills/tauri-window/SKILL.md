---
name: tauri-window
description: Tauri 2 窗口、托盘、菜单、通知与桌面交互。当需要创建多窗口、自定义标题栏、无边框/透明/置顶窗口、系统托盘、菜单、全局快捷键、单实例、开机启动、深链接或处理窗口事件时使用。
---

# 窗口与桌面 UI

## Overview

桌面应用与网页最大的差异在于窗口是"一等公民"：多窗口、托盘、菜单、快捷键、单实例、文件关联都属于应用架构的一部分。Tauri 2 把这些能力分成两条路径：

- 静态配置：`tauri.conf.json` 的 `app.windows`、`app.trayIcon`，适合启动时固定窗口与简单托盘。
- 运行时 API：`WebviewWindowBuilder`、`TrayIconBuilder`、`MenuBuilder`，适合动态窗口与复杂交互。

## 创建窗口

### 配置方式

```json
{
  "app": {
    "windows": [
      {
        "label": "main",
        "title": "My App",
        "width": 1200,
        "height": 800,
        "minWidth": 900,
        "minHeight": 600,
        "center": true,
        "visible": false
      }
    ]
  }
}
```

`visible: false` + 前端就绪后 `show()` 可以避免白屏闪烁。

### Rust 动态创建

```rust
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

#[tauri::command]
async fn open_settings(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(existing) = app.get_webview_window("settings") {
        existing.set_focus().map_err(|e| e.to_string())?;
        return Ok(());
    }

    WebviewWindowBuilder::new(&app, "settings", WebviewUrl::App("index.html".into()))
        .title("设置")
        .inner_size(800.0, 600.0)
        .min_inner_size(600.0, 400.0)
        .resizable(true)
        .center()
        .build()
        .map_err(|e| e.to_string())?;

    Ok(())
}
```

### 前端创建

```ts
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";

const win = new WebviewWindow("settings", {
  url: "/settings",
  title: "设置",
  width: 800,
  height: 600,
  center: true,
});

win.once("tauri://created", () => console.log("created"));
win.once("tauri://error", (event) => console.error(event.payload));
```

需要 `core:webview:allow-create-webview-window` 等权限，具体名称查 `gen/schemas`。

## 多窗口设计

| 模式 | 适用 | 注意 |
|---|---|---|
| 单主窗口 + 模态对话框 | 大多数工具 | 简单，状态集中 |
| 主窗口 + 独立工具窗口 | 设置、日志、预览 | 每窗口独立 WebView 上下文，状态不共享 |
| 多文档窗口 | 编辑器、浏览器类 | 需要按 label 管理窗口与数据 |
| 托盘常驻 + 无主窗口 | 后台工具 | 关闭窗口不退出，菜单控制 |

关键点：

- 每个窗口有唯一 `label`；权限按 label 匹配。
- 窗口之间通过 Rust 后端共享状态，用事件广播变更。
- 关闭窗口默认只是销毁该窗口，不会自动退出应用；需要在 `RunEvent::ExitRequested` 或 `CloseRequested` 中控制。

## 自定义标题栏

```json
{ "label": "main", "decorations": false, "transparent": false }
```

前端：

```html
<div data-tauri-drag-region class="titlebar">
  <span>My App</span>
  <div class="controls">
    <button @click="minimize">—</button>
    <button @click="toggleMaximize">□</button>
    <button @click="close">×</button>
  </div>
</div>
```

```ts
import { getCurrentWindow } from "@tauri-apps/api/window";

const appWindow = getCurrentWindow();
const minimize = () => appWindow.minimize();
const toggleMaximize = () => appWindow.toggleMaximize();
const close = () => appWindow.close();
```

需要 `core:window:allow-minimize`、`allow-toggle-maximize`、`allow-close` 等权限。拖动区域内的按钮要阻止事件冒泡，否则点击会变成拖动。

## 窗口事件与状态保存

```ts
const unlisten = await appWindow.onResized(({ payload: size }) => {
  console.log("resized", size);
});

await appWindow.onCloseRequested((event) => {
  // 阻止关闭并改为隐藏
  event.preventDefault();
  appWindow.hide();
});
```

窗口尺寸/位置持久化优先用 `tauri-plugin-window-state`：

```rust
tauri::Builder::default()
    .plugin(tauri_plugin_window_state::Builder::default().build())
```

它会在退出时保存、启动时恢复；多显示器变化导致位置越界时，仍需要业务层校正。

## 托盘

静态图标可在 `tauri.conf.json` 的 `app.trayIcon` 配置；动态菜单与事件用 Rust：

```rust
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;

let show = MenuItem::with_id(app, "show", "显示主窗口", true, None::<&str>)?;
let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
let menu = Menu::with_items(app, &[&show, &quit])?;

TrayIconBuilder::new()
    .icon(app.default_window_icon().unwrap().clone())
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
    .build(app)?;
```

`tauri` crate 需要启用 `tray-icon` feature；托盘常驻时还要在窗口关闭事件里阻止退出。

## 菜单

```rust
use tauri::menu::{MenuBuilder, MenuItemBuilder, SubmenuBuilder};

let new_item = MenuItemBuilder::with_id("new", "新建")
    .accelerator("CmdOrCtrl+N")
    .build(app)?;

let file = SubmenuBuilder::new(app, "文件").item(&new_item).separator().build()?;
let menu = MenuBuilder::new(app).item(&file).build()?;
app.set_menu(menu)?;
```

前端也有 `@tauri-apps/api/menu`，适合动态上下文菜单；能力受 `core:menu:*` 权限控制。

## 通知、快捷键与系统集成

| 能力 | 方案 | 备注 |
|---|---|---|
| 系统通知 | `tauri-plugin-notification` | 需要用户授权；Windows 需应用标识 |
| 全局快捷键 | `tauri-plugin-global-shortcut` | 处理注册失败与冲突 |
| 单实例 | `tauri-plugin-single-instance` | 纯 Rust，尽早注册 |
| 开机启动 | `tauri-plugin-autostart` | Windows 注册表 / Linux desktop entry |
| 深链接 | `tauri-plugin-deep-link` | 需在 `plugins.deep-link.desktop.schemes` 配置协议 |
| 文件关联 | `bundle.fileAssociations` + 启动参数处理 | 字段以 schema 为准 |
| 剪贴板 | `tauri-plugin-clipboard-manager` | 简单文本/图片读写 |
| 打开外部程序/URL | `tauri-plugin-opener` | 不要用 shell 拼命令 |

## 多显示器与 DPI

- 窗口尺寸 API 分逻辑像素（`LogicalSize`）与物理像素（`PhysicalSize`）；高分屏下二者不同。
- 获取缩放：`window.scale_factor()`；跨显示器移动时缩放因子可能变化，应监听 `ScaleFactorChanged`。
- 保存窗口位置时用逻辑坐标 + 显示器标识，恢复时检查显示器是否仍存在。
- 多显示器坐标可能为负值，不要假设左上角是 `(0,0)`。

## References

- 窗口/托盘/菜单/快捷键/单实例/深链接完整代码：`references/window-tray-menu.md`
- 配置字段：`../../docs/config-reference.md`
- 插件说明：`../../docs/plugins-catalog.md`
- 权限：`../tauri-security/SKILL.md`
