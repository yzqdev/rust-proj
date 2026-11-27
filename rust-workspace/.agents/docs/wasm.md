# WebAssembly（wasm32-unknown-unknown / WASI / 前端框架）

## 概念与用途

本机已安装 `wasm32-unknown-unknown` 目标（Rust 1.99.1 stable）。两个主要目标：

- `wasm32-unknown-unknown`：浏览器环境，无系统接口；通过 `wasm-bindgen` 与 JS 交互。安装：`rustup target add wasm32-unknown-unknown`。
- `wasm32-wasip1`：WASI 预览 1，命令行/服务端运行时（wasmtime/WasmEdge 等）；依赖 WASI 适配的 crate。安装命令以 `rustup target list` 当前输出为准（旧名 wasm32-wasi 已迁移，待核实）。
- 浏览器 UI：`Leptos` / `Yew` / `Dioxus`（组件式，各有响应式模型）；`Trunk` 构建/开发服务器。
- Nightly 特性：wasm 生态的部分优化（如 `wasm-opt` 使用）不是 Rust nightly 功能；若使用 `-Z` 标志（如 build-std）必须标注 `cargo +nightly`，本机默认 stable 不支持。

## 核心 API/配置

- `wasm_bindgen::prelude::*`：`#[wasm_bindgen]` 导出函数/类型到 JS；`extern "C" { fn js_func(...) }` 导入 JS 函数。
- `js_sys` / `web_sys`：JS 标准对象与 Web API 绑定；需按功能开启 feature（如 `web-sys` 的 `Window`、`Document`）。
- `wasm_bindgen_futures::spawn_local(future)` 在浏览器微任务上跑 Rust async（单线程，无 Tokio runtime，除非使用兼容层）。
- `wasm-bindgen-test`：`#[wasm_bindgen_test]`，通过 `wasm-pack test` 在浏览器/headless 运行。
- `wasm-pack build --target web` 生成 JS + wasm；`--target bundler` 供 webpack/vite。
- `Trunk.toml` + `trunk serve` / `trunk build --release` 构建前端应用。

## Cargo.toml 依赖片段

```toml
[lib]
crate-type = ["cdylib", "rlib"]

[dependencies]
wasm-bindgen = "0.2"
js-sys = "0.3"
web-sys = { version = "0.3", features = ["Window", "Document", "Element", "HtmlElement"] }
wasm-bindgen-futures = "0.4"
console_error_panic_hook = "0.1"

[dev-dependencies]
wasm-bindgen-test = "0.3"
# leptos = "0.7"   # 以 docs.rs 为准
# yew = "0.21"
# dioxus = "0.6"
```

## 可运行示例（浏览器）

```rust
use wasm_bindgen::prelude::*;
use web_sys::window;

#[wasm_bindgen]
pub fn greet(name: &str) -> String {
    format!("你好, {name}!")
}

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
    let Some(win) = window() else { return };
    let Some(doc) = win.document() else { return };
    let Some(body) = doc.body() else { return };
    let msg = greet("Rust");

    // 创建 DOM 元素；web-sys 方法多返回 Result，浏览器环境需处理
    if let Ok(el) = doc.create_element("p") {
        el.set_text_content(Some(&msg));
        let _ = body.append_child(&el);
    }
}

// 异步示例：在浏览器微任务上运行，不阻塞 UI
#[wasm_bindgen]
pub fn spawn_demo() {
    wasm_bindgen_futures::spawn_local(async {
        web_sys::console::log_1(&"异步任务已完成".into());
    });
}
```

JS 侧加载（由 wasm-pack `--target web` 生成）：

```javascript
import init, { greet } from './pkg/rust_demo.js';
await init();
console.log(greet('WASM'));
```

## 常见坑与修复

- `web-sys` 未启用对应 feature 时类型/方法不存在；按编译错误中的 feature 名补充。
- `std::thread::spawn` 在浏览器 wasm 中不可用（无线程，除非启用 wasm threads + SharedArrayBuffer）；用 `spawn_local`。
- Tokio `full` feature 在 `wasm32-unknown-unknown` 上可能无法编译；使用 `rt` + 浏览器兼容层或省略 Tokio，详见 [Tokio](tokio.md)。
- `#[wasm_bindgen(start)]` 只能有一个；破坏页面时先检查 panic hook 与控制台错误。
- 文件大小较大：使用 `wasm-pack build --release` 并考虑 `wasm-opt`（需单独安装 binaryen）；裁剪依赖与 feature。
- `wasm-bindgen` 版本必须与 wasm-bindgen CLI 完全匹配，否则报 “schema version mismatch”。
- WASI 与浏览器 target 的 crate 不通用：含 `std::fs`/`std::net` 的代码在浏览器 target 上可能编译通过但运行失败。
- 测试需 `wasm-pack test --headless --chrome`，本机 Docker 未安装，优先 use 本机 Chrome（待核实可用性）。

## 与其他方案对比

| 方案 | 场景 | 代价 |
|---|---|---|
| `wasm-bindgen` + 手写 DOM | 小工具、库 | 无组件模型 |
| `Leptos` | 细粒度响应式、全栈 | 概念较多 |
| `Yew` | 组件模型成熟 | 虚拟 DOM 开销 |
| `Dioxus` | 跨平台（Web/桌面） | 生态版本变化快 |
| WASI | 服务端/CLI 沙箱 | 浏览器不可用 |

- 桌面端见 [桌面开发](desktop.md)；跨平台条件编译见 [跨平台](cross-platform.md)。

## 官方文档

- https://rustwasm.github.io/docs/book/ / https://docs.rs/wasm-bindgen / https://docs.rs/web-sys
- https://rustwasm.github.io/wasm-bindgen/ / https://rustwasm.github.io/wasm-pack/ / https://trunkrs.dev/
- https://leptos.dev/ / https://yew.rs/ / https://dioxuslabs.com/
- 相关：[工具链](toolchain.md)、[异步基础](async-fundamentals.md)、[图形与游戏](graphics-games.md)
