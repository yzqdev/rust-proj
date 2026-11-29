# 运行流程、线程模型与生命周期

## 一、启动时序

```text
tauri build 时
  generate_context!() 读取配置、capabilities、图标 → 编译期嵌入

运行时
  1. main() → run()
  2. Builder 注册插件、invoke_handler、setup 回调
  3. 创建事件循环（tao）
  4. 执行 setup 回调（可创建窗口、注册托盘、初始化状态）
  5. 创建配置中的窗口，加载 devUrl / frontendDist
  6. WebView 加载前端，前端执行 JS
  7. 前端 invoke → Rust 命令 → 返回
  8. 用户关闭窗口/退出 → RunEvent::ExitRequested → Exit
```

`setup` 是同步回调，运行在事件循环初始化阶段。重活（大文件扫描、数据库连接）不建议直接阻塞在这里：

```rust
.setup(|app| {
    let handle = app.handle().clone();
    tauri::async_runtime::spawn(async move {
        if let Err(err) = init_database(&handle).await {
            tracing::error!(?err, "database init failed");
        }
    });
    Ok(())
})
```

## 二、线程与异步运行时

| 执行位置 | 典型内容 | 注意 |
|---|---|---|
| 主线程 / 事件循环 | 窗口、菜单、托盘、同步命令 | 不能长时间阻塞，否则界面卡顿、事件无响应 |
| Rust 异步运行时（`tauri::async_runtime`） | `async fn` 命令、后台任务 | 由 Tauri 管理，底层通常是 Tokio |
| 阻塞线程池 | `spawn_blocking` | 文件 IO、CPU 密集、同步数据库操作 |
| WebView 线程 | 前端 JS | 与 Rust 通过 IPC 通信 |

命令执行规则（Tauri 2）：

- `async fn` 命令在异步运行时上执行，适合 `await` 网络/数据库。
- 同步命令默认在主线程执行；耗时同步逻辑应改用 `async` 命令包 `spawn_blocking`，或加 `#[tauri::command(async)]`。
- 在异步任务中不要持有 `std::sync::Mutex` 跨 `.await`；改用 `tokio::sync::Mutex` 或缩短锁范围。
- `State` 中的共享数据必须是 `Send + Sync + 'static`。

```rust
// 阻塞任务放入阻塞线程池
#[tauri::command]
async fn hash_large_file(path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        // 同步、CPU 密集或阻塞 IO
        Ok::<_, std::io::Error>(format!("{path}:done"))
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}
```

## 三、IPC 通路

前端 `invoke` 的调用链大致为：

```text
前端 invoke(cmd, args)
  → WebView 内部 IPC（自定义协议 / postMessage，随平台实现不同）
  → Rust 侧命令分发
  → 参数反序列化（serde_json）
  → 执行命令
  → 返回值序列化为 JSON
  → 前端 Promise resolve / reject
```

由此可以推导出几条实践结论：

- 命令参数与返回值必须是 JSON 可表达的数据结构；二进制、超大对象需要重新设计（分片、文件、Channel）。
- 每次 IPC 都有序列化成本；高频小调用可合并，超大列表可考虑分页。
- 错误值也走序列化；错误类型必须实现 `Serialize`。
- 事件是单向推送，不会等待前端处理；需要确认送达时用命令返回或确认事件。

## 四、RunEvent 与退出

```rust
use tauri::{Manager, RunEvent};

let app = tauri::Builder::default()
    .build(tauri::generate_context!())
    .expect("failed to build app");

app.run(|app_handle, event| match event {
    RunEvent::Ready => {
        tracing::info!("app ready");
    }
    RunEvent::ExitRequested { api, code, .. } => {
        // 默认所有窗口关闭后退出；需要托盘常驻时阻止退出
        if should_keep_running(app_handle) {
            api.prevent_exit();
        }
        tracing::info!(?code, "exit requested");
    }
    RunEvent::Exit => {
        // 最后清理：flush 日志、关闭数据库连接池
    }
    _ => {}
});
```

托盘常驻应用通常组合：

1. `builder.on_window_event` 拦截 `CloseRequested`，隐藏窗口并阻止关闭。
2. `RunEvent::ExitRequested` 中 `prevent_exit`，只有托盘菜单"退出"才真正退出。
3. 退出前显式 `app.exit(0)` 或设置标志放行。

## 五、窗口与 WebView 的关系

- 一个窗口（`Window`）对应一个顶层窗口；一个 WebView（`Webview`）承载页面。
- 常见桌面应用是"一窗口一 WebView"；多 WebView 场景（同一窗口内多个页面）属于进阶用法。
- `WebviewWindow` 是同时管理窗口与 WebView 的便捷类型，前端 `getCurrentWindow()` / `getCurrentWebviewWindow()` 分别对应不同 API。
- 窗口 label 是权限匹配、事件定向、前端获取窗口的依据，必须唯一且稳定。

## 六、插件初始化顺序

Builder 上注册的插件按添加顺序初始化。几个经验规则：

- `single-instance` 应尽早注册（通常第一个），避免第二个实例完成初始化后才退出。
- 日志插件尽早注册，便于捕获后续初始化错误。
- 依赖其他插件能力的插件放在其后。
- 插件状态通过 `app.manage` 或插件内部管理，避免与业务状态混用同一个全局锁。

## 七、移动端入口

```rust
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() { /* ... */ }
```

桌面端 `main.rs` 调用 `run()`；移动端由生成的 Android/iOS 工程调用同一入口。桌面专属代码（托盘、窗口装饰、注册表）应使用 `#[cfg(desktop)]` 或 `#[cfg(target_os = ...)]` 隔离，避免移动端编译失败。

## 八、启动性能的关注点

- `setup` 中同步执行的初始化越少，首屏越快。
- 窗口配置 `visible: false`，前端准备完毕后再 `show()`，可避免白屏闪烁。
- 避免在启动时初始化所有插件与数据库连接；按需延迟。
- 大量静态资源会延长 WebView 加载时间；前端代码分割与资源压缩同样影响启动。
