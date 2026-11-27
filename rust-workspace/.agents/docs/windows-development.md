# Windows 平台开发（windows-rs / Win32）

## 概念与用途

本机环境：Windows 10 专业版 22H2（10.0.19045.6456），Rust 1.99.1 stable，目标 `x86_64-pc-windows-msvc`。`windows-rs` 是微软官方绑定，提供两层：

- `windows`：高层、符合 Rust 习惯的封装（部分 API 带 RAII/安全包装），按 feature 裁剪模块。
- `windows-sys`：原始 FFI 声明（仅函数/常量/类型），无方法语法，适合追求编译速度与最小依赖。

覆盖场景：进程/线程、文件系统、注册表、Windows 服务、命名管道、DLL、COM 基础、ETW。版本与 feature 名以 docs.rs / 官方仓库为准，本文 feature 名按 `windows` 0.58+ 风格书写（待核实当前版）。

## 核心 API/配置

- feature 按命名空间启用：`Win32_Foundation`、`Win32_System_Threading`、`Win32_UI_WindowsAndMessaging`、`Win32_System_Registry`、`Win32_System_Pipes` 等。
- 宽字符串：`windows::core::w!("文本")` 生成 `PCWSTR`（0.58+；旧版用 `OsStr::to_wide_string()`，待核实）。
- 句柄：`HWND` / `HANDLE` 等是 newtype；`HANDLE::default()` 或 `INVALID_HANDLE_VALUE` 表示无效值，使用前检查。
- 错误：`windows::core::Error` / `Win32` 函数返回 `windows::core::Result<T>`；部分函数返回 `BOOL`，需 `if !ok { Error::from_win32() }`。
- unsafe 边界：Win32 调用本身多为 `unsafe fn`；原始指针参数必须保证生命周期、对齐、非空，回调必须满足调用约定。
- 注册表：`RegOpenKeyExW` + `RegQueryValueExW` + `RegCloseKey`；优先使用 RAII 封装或确保提前返回时也关闭句柄。
- 命名管道：见 [系统编程](systems-programming.md) 的 IPC 部分与 `interprocess`。

## Cargo.toml 依赖片段

```toml
[target.'cfg(windows)'.dependencies]
windows = { version = "0.58", features = [
    "Win32_Foundation",
    "Win32_System_Threading",
    "Win32_UI_WindowsAndMessaging",
] }
# windows-sys = { version = "0.59", features = ["Win32_Foundation", "Win32_System_Threading"] }
```

## 可运行示例（完整，中文注释）

```rust
#[cfg(windows)]
fn main() -> windows::core::Result<()> {
    use windows::{
        core::w,
        Win32::{
            System::Threading::GetCurrentProcessId,
            UI::WindowsAndMessaging::{MessageBoxW, MB_ICONINFORMATION, MB_OK},
        },
    };

    // 1) 调用无副作用的 Win32 函数获取当前进程 ID
    let pid = unsafe { GetCurrentProcessId() };
    println!("当前进程 ID: {pid}");

    // 2) MessageBoxW 是 unsafe FFI：参数均为合法的宽字符串字面量（由 w! 生成）
    // HWND 用 default() 表示无父窗口；返回值为用户点击的按钮 ID
    let result = unsafe {
        MessageBoxW(
            Default::default(),
            w!("Rust 调用 Win32 成功"),
            w!("演示"),
            MB_OK | MB_ICONINFORMATION,
        )
    };
    println!("MessageBox 返回: {result}");
    Ok(())
}

#[cfg(not(windows))]
fn main() {
    eprintln!("此示例仅支持 Windows");
}
```

## 常见坑与修复

- 未启用对应 feature 时模块不存在（`unresolved import windows::Win32::...`）；按错误信息中的命名空间名补 feature。
- `w!` 宏仅接受字符串字面量；运行期字符串用 `windows::core::HSTRING::from(s)` 或 `OsString::encode_wide`（API 名以 docs.rs 为准）。
- 忘记 `unsafe` 或把 Win32 指针当 Rust 引用长期持有：句柄关闭/内存释放后使用会 UB；用 RAII 封装并在作用域结束关闭。
- 32 位与 64 位目标下 `usize`/指针宽度不同；句柄不要用 `u32` 中转。
- 注册表函数返回 `ERROR_FILE_NOT_FOUND` 时应按业务处理，而不是一律 panic。
- Windows 服务需要 `windows-service` 等 crate 与 SCM 交互；普通控制台程序不能直接当服务运行（待核实具体 crate 版本）。
- COM 初始化需要 `CoInitializeEx` / `CoUninitialize` 成对调用，且必须在调用 COM 的同一线程；用 `windows` 提供的初始化守卫（若版本支持，待核实）。
- ETW 相关 API 分散在多个 feature，事件提供程序注册/写入示例以官方仓库 samples 为准。

## 与其他方案对比

| 方案 | 适用 | 代价 |
|---|---|---|
| `windows` | 常规 Win32/WinRT 调用 | 依赖较大，feature 需管理 |
| `windows-sys` | 只需少量 API、追求编译速度 | 全 unsafe，需自行管理资源 |
| `interprocess` | 跨平台 IPC | 平台细节被抽象，特殊选项不可控 |
| `nix` | Unix 平台 | Windows 不可编译 |

- FFI 通用规则见 [FFI](ffi.md)；平台条件编译见 [跨平台](cross-platform.md)；unsafe 审查要点见 [Unsafe 与底层](unsafe-low-level.md)。

## 官方文档

- https://github.com/microsoft/windows-rs / https://docs.rs/windows / https://docs.rs/windows-sys
- https://learn.microsoft.com/en-us/windows/win32/api/ （Win32 API 参考）
- 相关：[系统编程](systems-programming.md)、[FFI 互操作](ffi-interop.md)、[跨平台开发](cross-platform.md)
