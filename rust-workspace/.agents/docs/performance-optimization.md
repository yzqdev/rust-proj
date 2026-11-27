# 性能优化（零拷贝、分配、SIMD、并发、编译选项）

## 概念与用途

优化顺序：先基准确认瓶颈（见 [性能剖析](performance-profiling.md)），再按层次处理：数据结构 → 算法 → 分配 → 并发 → 编译选项。避免未经测量的“微优化”。

## 核心 API/配置

- 零拷贝：`Bytes`（引用计数缓冲）、`Cow<'a, str>`（按需拥有）、切片 `&[u8]` 代替 `Vec<u8>` 传递；避免不必要的 `clone`/`to_vec`。
- 减少分配：`Vec::with_capacity`、`SmallVec<[T; N]>`、`String::with_capacity`、`iter().collect::<String>()` 代替多次 `push_str` 扩容。
- SIMD：稳定版通过 std 的 `core::arch` intrinsics（如 `std::arch::x86_64`）实现，需 `#[target_feature(enable = "avx2")]` 与运行时 CPU 检测； portable_simd 仍是 nightly 特性（必须标注 `cargo +nightly`，`#![feature(portable_simd)]`，本机默认 stable 不可用）。
- 缓存友好：结构体数组（SoA）优于数组结构体（AoS）用于批量数值计算；热点字段放在一起减少 cache miss。
- 内联/LTO/PGO：`[profile.release] lto = "thin"`、`codegen-units = 1`、`panic = "abort"`（不可捕获 panic 时）；PGO 需要 llvm-profdata，流程以 rustc 文档为准。
- 并行与异步：CPU 密集用 rayon，I/O 密集用 Tokio；不要在 async 任务里做长 CPU 计算（会阻塞 worker）。
- 锁竞争：缩小临界区、用无锁/分片结构（`DashMap`）、消息传递替代共享状态。
- 分支预测：把最可能分支放前面、用 `#[cold]` 标注冷路径、`unlikely` 提示在 stable 上需 `std::hint::cold_path()`（API 稳定性待核实）。

## Cargo.toml 依赖片段

```toml
[dependencies]
bytes = "1"
smallvec = "1"
dashmap = "6"

[profile.release]
opt-level = 3
lto = "thin"
codegen-units = 1
panic = "abort"    # 若依赖 catch_unwind，则不要设置 abort
# debug = 1        # 需要火焰图符号时临时开启
```

## 可运行示例（中文注释）

```rust
use bytes::Bytes;
use smallvec::{smallvec, SmallVec};
use std::borrow::Cow;

// Bytes 克隆是 O(1) 引用计数，适合网络/缓存场景
fn first_byte(data: Bytes) -> Option<u8> {
    data.first().copied() // 借用底层缓冲，不复制整块数据
}

// 小集合内联存储：元素少时避免堆分配
fn small_ids() -> SmallVec<[u32; 4]> {
    smallvec![1, 2, 3]
}

// Cow：无需修改时借用，需要修改时才分配
fn ensure_suffix<'a>(s: &'a str) -> Cow<'a, str> {
    if s.ends_with('\n') {
        Cow::Borrowed(s)
    } else {
        Cow::Owned(format!("{s}\n"))
    }
}

fn main() {
    let data = Bytes::from_static(b"hello");
    let copy = data.clone(); // 零拷贝克隆
    println!("{:?} {:?}", first_byte(data), copy.len());

    let ids = small_ids();
    println!("内联元素数: {}", ids.len());

    let text = ensure_suffix("line");
    println!("{text:?}");
}
```

## 常见坑与修复

- `Bytes::clone` 零拷贝，但 `BytesMut` 的写入可能触发 copy-on-write；共享时先 `make_mut`（API 名待核实）。
- `Vec::with_capacity` 估算过小仍会扩容；过大浪费内存，用基准确定。
- `SmallVec<[T; N]>` 的 N 过大会增大栈帧/结构体尺寸，可能反而变慢。
- SIMD 的 `#[target_feature]` 函数只能在支持该特性的 CPU 上调用；先运行时检测再分派，否则非法指令崩溃。
- `panic = "abort"` 使 `catch_unwind` 失效；库或需要 panics 转错误的程序不要启用。
- `lto = "fat"` + `codegen-units = 1` 编译很慢；CI 开发构建用默认，发布构建才开启。
- `DashMap` 分片锁仍有锁；高冲突场景用 `sharded` 设计或单线程聚合后批量写入。
- 过早并行化小任务：线程调度开销大于收益；用 criterion 找阈值。
- 分支提示在 stable 上的可用 API 随版本变化；不确定时写“待核实”，用重构（查表/提前返回）替代依赖提示。

## 与其他方案对比

| 技术 | 收益 | 代价 |
|---|---|---|
| 零拷贝 | 减少大缓冲复制 | 生命周期/所有权更复杂 |
| 减少分配 | 降低 malloc 压力 | 容量估算需调参 |
| SIMD | 数值吞吐提升 | 平台相关、维护难 |
| rayon 并行 | CPU 密集加速 | 需 Send/Sync，调度开销 |
| Tokio 任务 | I/O 并发 | 阻塞任务会拖垮 runtime |
| LTO/PGO | 少量提升（典型个位数百分比） | 构建时间长 |

- 测量方法见 [性能剖析](performance-profiling.md)；unsafe intrinsics 的边界见 [Unsafe 与底层](unsafe-low-level.md)；数据结构见 [高级类型](advanced-types.md)、[工具 crate](crates-utilities.md)。

## 官方文档

- https://doc.rust-lang.org/reference/attributes/codegen.html / https://doc.rust-lang.org/std/arch/index.html
- https://doc.rust-lang.org/cargo/reference/profiles.html
- https://docs.rs/bytes / https://docs.rs/smallvec / https://docs.rs/rayon / https://docs.rs/dashmap
- 相关：[性能剖析](performance-profiling.md)、[并发](concurrency.md)、[Tokio](tokio.md)
