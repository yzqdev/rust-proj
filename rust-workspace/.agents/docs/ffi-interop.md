# FFI 互操作（C/C++/Python/Java/C#/Node.js/Uniffi）

## 概念与用途

跨语言边界的共同问题：类型映射、内存所有权、异常/错误传递、线程与 GIL、构建/分发。选型：

| 目标 | 方案 | 备注 |
|---|---|---|
| C | 手写 `extern "C"` + `#[repr(C)]` | 见 [FFI 基础](ffi.md) |
| C++ | `cxx` / `autocxx` | 安全封装、异常转换 |
| Python | `pyo3` + `maturin` | 扩展模块/原生扩展 |
| Java | `jni` crate | 需 JNI 头文件与 JVM |
| C# | P/Invoke（C ABI DLL） | `uniffi` 绑定是否支持 C# 待核实 |
| Node.js | `napi-rs` | N-API 稳定 ABI |
| 多语言统一 | `uniffi` | 从 UDL 生成多语言绑定 |

## 核心 API/配置

- `pyo3`：`#[pyfunction]`、`#[pymodule]`；`PyResult<T>` 映射 Python 异常；GIL 用 `Python::allow_threads` 释放（约束：内部不可触碰 Python 对象）。
- `maturin develop` 在本机安装开发版；`maturin build --release` 产出 wheel。
- `jni`：`JNIEnv` + `JClass`；Java 异常通过 `env.throw_new("java/lang/RuntimeException", msg)` 抛出后返回默认值。
- `napi-rs`：`#[napi]` 宏导出 Rust 函数，返回 `Result<T, napi::Error>`；产物 `.node` 由 Node 加载。
- `uniffi`：定义 UDL 接口，用 `uniffi::setup_scaffolding!()` 生成各语言胶水；当前支持语言列表以官方仓库为准。
- C#：把 Rust crate 编译为 `cdylib`，C# 侧用 `[DllImport]` 声明；字符串用 `MarshalAs(UnmanagedType.LPUTF8Str)`（具体封送方式按 .NET 版本核实）。

## Cargo.toml 依赖片段

```toml
[lib]
crate-type = ["cdylib"]   # 供 Python/Node/C# 加载；纯 Rust 可执行文件用 bin

[dependencies]
pyo3 = { version = "0.23", features = ["extension-module"] }  # 以 docs.rs 为准
# jni = "0.21"
# napi = "2"; napi-derive = "2"
# uniffi = "0.29"
# cxx = "1"
```

## 可运行示例（中文注释）

### Rust 导出 Python 扩展

```rust
use pyo3::prelude::*;

// Rust 函数暴露为 Python 函数；错误自动映射为 Python 异常
#[pyfunction]
fn add(a: i64, b: i64) -> PyResult<i64> {
    Ok(a + b)
}

#[pymodule]
fn rust_demo(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(add, m)?)?;
    Ok(())
}
```

Python 侧：

```python
import rust_demo
print(rust_demo.add(1, 2))  # 3
```

### C# 侧 P/Invoke 声明（Rust 导出 cdylib）

```csharp
using System;
using System.Runtime.InteropServices;

public static class Native {
    // Rust 端: #[no_mangle] pub extern "C" fn distance_sq(x: i32, y: i32) -> i32
    [DllImport("rust_demo")]
    public static extern int distance_sq(int x, int y);
}
```

> Python `pyo3` 示例的 `Bound<'_, PyModule>` 签名适用于 pyo3 0.21+；旧版用 `&PyModule`，以 docs.rs 为准。

## 常见坑与修复

- Python 扩展模块必须 `crate-type = ["cdylib"]` 且启用 `extension-module` feature；误加 `lib` 会导致链接冲突。
- `pyo3` 扩展模块在 Linux/macOS 禁止链接 `libpython`，Windows 上符号解析方式不同；以 maturin 文档为准。
- Java/jni 回调进入 JVM 前需取得 `JNIEnv`，子线程需 `AttachCurrentThread`；不可跨线程持有 `JNIEnv`。
- `napi-rs` 的异步任务要求数据 `Send`；Node 主线程对象不能跨到 worker。
- C# P/Invoke 的结构体布局需 `[StructLayout(LayoutKind.Sequential)]` 与 Rust `#[repr(C)]` 对应；bool/字符编码差异常见。
- 异常不可跨越 `extern "C"` 边界：Rust panic 应用 `catch_unwind` 捕获并转成错误码/异常。
- 内存分配器边界：跨边界传递的 buffer 必须约定分配/释放方；提供显式 `*_free` 函数。
- `uniffi` 的 UDL 类型与 Rust 类型不一致会在构建期报错；公共 API 先稳定类型再生成绑定。

## 与其他方案对比

- `pyo3 + maturin` vs `cffi`/`ctypes`：前者类型安全、性能高；后者无需编译扩展但接口受限。
- `jni` vs JNA/JNR：前者 Rust 端控制力强；后者 Java 侧更简单但性能与类型安全较弱。
- `napi-rs` vs Node 原生 addon：N-API 提供跨 Node 版本 ABI 稳定性，优先选前者。
- `uniffi` vs 逐语言手写绑定：统一接口定义减少重复，但生成代码调试难度更高。
- 底层规则见 [FFI 基础](ffi.md)；Windows DLL 场景见 [Windows 开发](windows-development.md)。

## 官方文档

- https://pyo3.rs / https://www.maturin.rs / https://docs.rs/jni
- https://napi.rs / https://docs.rs/napi / https://mozilla.github.io/uniffi-rs/
- https://docs.rs/cxx / https://docs.microsoft.com/en-us/dotnet/standard/native-interop/pinvoke
- 相关：[FFI](ffi.md)、[跨平台开发](cross-platform.md)、[系统编程](systems-programming.md)
