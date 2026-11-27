# FFI 基础（extern "C"、布局、所有权、构建工具）

## 概念与用途

FFI（Foreign Function Interface）使 Rust 与 C/C++ 等语言互操作。核心风险点：ABI 匹配、类型布局、字符串/指针表示、内存所有权跨边界、异常不可跨越 C ABI。相关互操作语言方案见 [FFI 互操作](ffi-interop.md)，Windows API 见 [Windows 开发](windows-development.md)。

## 核心 API/配置

- 函数：`extern "C" fn add(a: i32, b: i32) -> i32`；导出给 C 用 `#[no_mangle]`（或新版 `#[unsafe(no_mangle)]`，Rust 2024 要求 unsafe 属性，待核实稳定版 lint 行为）加 `pub extern "C"`。
- 结构体：`#[repr(C)]` 保证字段顺序与 C 一致；`#[repr(transparent)]` 用于单字段包装。
- 字符串：C 字符串以 NUL 结尾，Rust `String`/`&str` 不是；传递用 `CString::new(s)?` + `.as_ptr()`。
- 指针：用 `*const T` / `*mut T`；空指针用 `std::ptr::null()`；从 C 接收指针后必须校验非空再解引用。
- 所有权：谁分配谁释放；Rust 分配的内存不能交给 C 的 `free`，C 分配的内存不能交给 Rust 的 `Vec`/`Box` 析构。
- 回调：`Option<unsafe extern "C" fn(*mut c_void)>` 表示可空函数指针；回调中不可 panic（abort）。
- 构建：`bindgen` 从 C 头文件生成 Rust 绑定；`cbindgen` 从 Rust 生成 C 头文件；`cc` / `cmake` 编译 C/C++ 源码；`cxx` / `autocxx` 提供更安全的 C++ 互操作。

## Cargo.toml 依赖片段

```toml
[dependencies]
libc = "0.2"

[build-dependencies]
cc = "1"
bindgen = "0.71"     # 以 docs.rs 为准
# cmake = "0.1"
# cbindgen = "0.27"  # 通常作为 CLI 工具
# cxx = "1"
```

`build.rs` 示例：

```rust
fn main() {
    cc::Build::new().file("src/native/add.c").compile("native_add");
    println!("cargo:rerun-if-changed=src/native/add.c");
}
```

## 可运行示例（中文注释）

```rust
use std::ffi::{c_char, c_int, CStr, CString};
use std::ptr;

// 从 C 侧导入函数（符号名由链接器解析）
unsafe extern "C" {
    fn puts(s: *const c_char) -> c_int;
}

// 导出给 C 调用：#[repr(C)] 保证布局与 C struct 一致
#[repr(C)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

// Rust 2024 中 no_mangle 属性需写成 unsafe 属性；以编译器 lint 为准
#[unsafe(no_mangle)]
pub extern "C" fn distance_sq(a: Point, b: Point) -> i32 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    dx * dx + dy * dy
}

fn main() {
    // CString 保证以 NUL 结尾；若内容含 NUL 则构造失败
    let msg = CString::new("hello from Rust").unwrap();
    let ret = unsafe { puts(msg.as_ptr()) }; // unsafe：FFI 调用
    if ret < 0 {
        eprintln!("puts 失败");
    }

    // 接收 C 字符串指针时：非空检查 + CStr 转换，不持有超出生命周期的引用
    let ptr: *const c_char = msg.as_ptr();
    if !ptr.is_null() {
        let s = unsafe { CStr::from_ptr(ptr) };
        println!("回读: {:?}", s.to_str());
    }
    let _ = ptr::null::<Point>();
}
```

> 链接 `puts` 依赖 libc；Windows MSVC 下符号可能来自 CRT。若链接失败，改用自定义 C 文件 + `cc` 构建并声明对应 `extern "C"` 函数。

## 常见坑与修复

- ABI 不匹配：`extern "C"` 与对方声明的调用约定不同导致栈破坏；Windows 上 stdcall/fastcall 需明确属性（待核实当前 `windows` 绑定写法）。
- `#[repr(Rust)]` 默认布局不可依赖；跨语言结构体必须 `#[repr(C)]`。
- `bool` 在 C/C++ 与 Rust 的表示/尺寸可能不同；跨边界用 `u8` 或 C 的 `bool` 绑定类型。
- C 字符串含内部 NUL 时 `CString::new` 返回 `NulError`；不要手动截断。
- 回调 panic 跨越 FFI 边界会 abort；在回调入口用 `catch_unwind` 转成错误码。
- 线程安全：C 侧保存的 Rust 指针在异步回调中使用时，需确认对象仍存活且未移动；用 `Arc` 固定引用计数。
- `bindgen` 需要 libclang；CI 镜像里缺失会构建失败。
- 静态库顺序：链接器对 C 静态库的顺序敏感，`cc` crate 会处理常见情况，手写 `rustc` 链接时需调整。

## 与其他方案对比

- 手写 extern + `cc` vs `bindgen`：接口稳定且小可手写；大型 C 库头文件用 `bindgen` 自动生成。
- `cxx` vs 手写 FFI：`cxx` 用 `Bridge` 生成安全包装，支持 C++ 类型/异常，推荐 C++ 场景；纯 C 用 `bindgen`。
- `autocxx` 在 `cxx` 基础上自动从头文件生成桥接（维护状态待核实）。
- `cbindgen` 用于 Rust 库导出头文件，适合 Rust 实现被 C 调用。
- 更高层语言绑定见 [FFI 互操作](ffi-interop.md)；底层内存规则见 [Unsafe 与底层](unsafe-low-level.md)。

## 官方文档

- https://doc.rust-lang.org/nomicon/ffi.html / https://doc.rust-lang.org/reference/items/external-blocks.html
- https://docs.rs/libc / https://docs.rs/bindgen / https://docs.rs/cbindgen / https://docs.rs/cc
- https://docs.rs/cxx / https://cxx.rs/ / https://github.com/google/autocxx
- 相关：[系统编程](systems-programming.md)、[跨平台开发](cross-platform.md)、[Windows 开发](windows-development.md)
