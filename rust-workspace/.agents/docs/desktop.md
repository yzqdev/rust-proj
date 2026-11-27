# 桌面开发（Tauri / egui / iced / Slint / Dioxus Desktop）

## 概念与用途

| 方案 | 模型 | 适合 |
|---|---|---|
| Tauri | Rust 后端 + 系统 WebView 前端 | Web 技术栈做 UI，二进制小 |
| egui / eframe | 立即模式 GUI | 工具面板、调试器 |
| iced | Elm 风格响应式 | 跨平台原生 GUI |
| Slint | 声明式 UI 语言 + Rust 逻辑 | 嵌入式/桌面统一 |
| Dioxus Desktop | React 风格组件 + WebView | 与 Web 共用代码 |
| winit / wgpu | 窗口与 GPU 底层 | 自研引擎/游戏 |

本机 Windows 10 + Rust 1.99.1 stable；Tauri 在 Windows 需要 WebView2（Win10 部分版本需安装 Evergreen Runtime，待核实当前机器是否已装）。版本以 docs.rs / 官方仓库为准。

## 核心 API/配置

- `eframe::run_native("app", options, Box::new(|cc| Ok(Box::new(MyApp::new(cc)))))`；`egui::CentralPanel::default().show(ctx, |ui| ...)` 每帧绘制。
- `iced`：`Application` trait 的 `new/update/view/subscription`；消息驱动，状态在 `update` 中变更。
- `Slint`：`.slint` 文件声明 UI，`slint::include_modules!()` 生成 Rust 类型；回调用 `on_*` 绑定。
- Tauri：`#[tauri::command]` 暴露 Rust 函数给前端；`tauri::Builder::default().invoke_handler(...)` 注册。
- `winit` 管窗口/事件循环；`wgpu` 管 GPU 渲染；二者组合用于 Bevy 等引擎底层。

## Cargo.toml 依赖片段

```toml
[dependencies]
eframe = "0.31"       # 以 docs.rs 为准
egui = "0.31"
# iced = "0.13"
# slint = "1"
# dioxus = { version = "0.6", features = ["desktop"] }
# tauri = { version = "2", features = [] }  # 需 build-dependencies tauri-build

[build-dependencies]
# tauri-build = "2"
# slint-build = "1"
```

## 可运行示例（egui 立即模式，中文注释）

```rust
use eframe::egui;

struct MyApp {
    name: String,
    count: u32,
}

impl Default for MyApp {
    fn default() -> Self {
        Self { name: "Rust".into(), count: 0 }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("桌面示例");
            ui.horizontal(|ui| {
                ui.label("姓名:");
                ui.text_edit_singleline(&mut self.name); // 文本输入直接绑定字段
            });
            if ui.button("加一").clicked() {
                self.count += 1;
            }
            ui.label(format!("你好 {}，计数 {}", self.name, self.count));
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "egui demo",
        options,
        Box::new(|_cc| Ok(Box::new(MyApp::default()))),
    )
}
```

## 常见坑与修复

- `eframe` 各版本 `run_native` 的签名与 `App::update` 返回类型可能变化；按 docs.rs 对应版本示例调整。
- egui 是立即模式：每帧都会调用 `update`，不要在 `update` 里做阻塞 I/O 或重复分配大对象。
- iced 的 `view` 只描述 UI，状态修改必须在 `update` 中；在 `view` 里修改状态会 panic。
- Tauri 前端与后端通信需序列化命令参数；命令函数返回 `Result<T, String>` 便于错误传递。
- WebView2 缺失会导致 Tauri/Dioxus Desktop 启动失败；检查运行时是否安装。
- Slint 的 `.slint` 文件需要 build script 生成绑定；修改 UI 后重新构建。
- 自绘窗口（winit + wgpu）需处理 DPI 缩放与窗口重建；平台差异见 [跨平台](cross-platform.md)。
- 打包分发（安装包/签名）不在本文范围，按各框架官方打包文档操作。

## 与其他方案对比

- Tauri vs Electron：前者二进制小、内存低，前端 WebView 行为受系统影响；后者一致性更好但体积大。
- egui vs iced：前者开发快、适合工具类；后者架构清晰、适合长期维护的应用。
- Slint vs Dioxus：前者 UI 语言独立、可嵌嵌入式；后者组件模型对 Web 开发者更友好。
- winit/wgpu vs 框架：直接控制渲染代价高，适合游戏/模拟器，见 [图形与游戏](graphics-games.md)。
- Web 复用见 [WASM](wasm.md)、[Web 框架](web-frameworks.md)。

## 官方文档

- https://docs.rs/egui / https://docs.rs/eframe / https://github.com/emilk/egui
- https://docs.rs/iced / https://slint.dev/ / https://dioxuslabs.com/ / https://tauri.app/
- https://docs.rs/winit / https://docs.rs/wgpu
- 相关：[跨平台开发](cross-platform.md)、[图形与游戏](graphics-games.md)、[系统编程](systems-programming.md)
