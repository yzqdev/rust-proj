# Unsafe 与底层内存（裸指针、布局、原子、UB、Miri）

## 概念与用途

`unsafe` 不是“关闭检查”，而是把维护某些不变量的责任交给程序员。常见用途：FFI（见 [FFI](ffi.md)）、自定义容器、零拷贝解析、原子与无锁结构、访问硬件/系统 API。所有 unsafe 块都应能在注释中说明“为什么安全”。

## 核心 API/配置

- 裸指针：`*const T` / `*mut T`，解引用必须在 `unsafe` 中；用 `NonNull<T>` 表达非空、`MaybeUninit<T>` 表达未初始化内存、`ManuallyDrop<T>` 阻止自动析构。
- 布局：`std::mem::{size_of, align_of, align_of_val}`；`#[repr(C)]` / `#[repr(transparent)]` / `#[repr(packed)]`（packed 字段引用需小心未对齐访问）。
- `MaybeUninit<T>`：初始化用 `.write(value)`，完成后 `unsafe { assume_init() }`；失败路径不能调用 `assume_init`。
- `ManuallyDrop<T>`：手动析构用 `unsafe { ManuallyDrop::drop(&mut field) }`。
- 原子：`std::sync::atomic::{AtomicUsize, Ordering}`；`Relaxed`（仅原子性）、`Acquire`/`Release`（同步）、`SeqCst`（全局顺序）。
- UB 典型来源：空指针解引用、越界、悬垂引用、别名违反、未初始化内存读取、数据竞争、错误布局假设。
- 验证工具：`cargo +nightly miri test`（Miri 是 nightly-only，必须标注；本机默认 stable 1.99.1 不支持）；Sanitizer（`cargo +nightly -Zsanitizer=address`，nightly-only）；`cargo test --release` 与 debug assertion 对照。

## Cargo.toml 依赖片段

```toml
[dependencies]
bytemuck = "1"      # 安全/POD 类型转换辅助
# libc = "0.2"

# Nightly 工具需单独安装工具链（不是项目依赖）：
# rustup toolchain install nightly --component miri
# rustup component add rust-src --toolchain nightly
```

## 可运行示例（中文注释）

```rust
use std::mem::{align_of, size_of, MaybeUninit};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicUsize, Ordering};

fn main() {
    // 布局信息：跨 FFI 前必须核对
    println!("u64 大小={}, 对齐={}", size_of::<u64>(), align_of::<u64>());

    // 未初始化缓冲：先 write 再 assume_init，失败路径不读取
    let mut buf = MaybeUninit::<u32>::uninit();
    buf.write(42);
    let value = unsafe { buf.assume_init() }; // 安全前提：已完全初始化
    println!("value = {value}");

    // NonNull 表达非空指针；仍需在有效生命周期内使用
    let mut x = 7u32;
    let ptr = NonNull::from(&mut x);
    unsafe {
        *ptr.as_ptr() += 1; // 安全前提：ptr 非空且 x 仍存活、无冲突借用
    }
    println!("x = {x}");

    // 原子计数：Relaxed 仅保证原子性，不建立跨线程 happens-before
    let counter = AtomicUsize::new(0);
    counter.fetch_add(1, Ordering::Relaxed);
    println!("counter = {}", counter.load(Ordering::Relaxed));
}
```

## 常见坑与修复

- `&` / `&mut` 必须满足对齐、非空、有效值、生命周期与别名规则；从裸指针创建引用前逐项核对。
- `MaybeUninit::assume_init()` 读取未初始化字节是 UB；结构体部分字段初始化时逐字段初始化或改用 `MaybeUninit<[T; N]>` 精确管理。
- `#[repr(packed)]` 字段地址可能未对齐，不能直接取引用；用 `std::ptr::read_unaligned`。
- `ManuallyDrop` 忘记手动析构会泄漏；提前 return 的路径也要处理。
- `Ordering::Relaxed` 不能用于发布初始化数据；生产者用 `Release` store，消费者用 `Acquire` load。
- 数据竞争：两个线程无同步地写同一非原子字段是 UB；用原子或互斥锁。
- `unsafe fn` 的调用方必须遵守文档化前提；函数体应写 `# Safety` 段落。
- Miri 不能覆盖所有 FFI/系统调用行为；FFI 边界仍需人工审查与 C 侧测试交叉验证。
- Sanitizer 与 Miri 都是 nightly-only（需 `cargo +nightly`），本机 stable 默认不可用；不要写成 stable 可直接运行。

## 与其他方案对比

| 工具 | 检查内容 | 可用性 |
|---|---|---|
| Miri | UB、别名、未初始化 | nightly-only |
| AddressSanitizer | 越界、use-after-free | nightly-only（` -Zsanitizer`） |
| Valgrind | 内存错误（Linux） | 外部工具 |
| debug assertions | 溢出/越界索引 | stable 默认 |
| `cargo clippy` | 静态检查 | stable |

- FFI 边界见 [FFI](ffi.md)；平台 API 见 [Windows 开发](windows-development.md)；性能动机见 [性能优化](performance-optimization.md)。

## 官方文档

- https://doc.rust-lang.org/nomicon/ / https://doc.rust-lang.org/std/mem/struct.MaybeUninit.html
- https://doc.rust-lang.org/std/sync/atomic/index.html / https://doc.rust-lang.org/reference/behavior-considered-undefined.html
- https://github.com/rust-lang/miri / https://doc.rust-lang.org/unstable-book/compiler-flags/sanitizer.html
- 相关：[所有权与内存](ownership-and-memory.md)、[并发](concurrency.md)、[代码质量](code-quality.md)
