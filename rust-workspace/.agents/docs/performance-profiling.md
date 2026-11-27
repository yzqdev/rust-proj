# 性能剖析（CPU / 内存 / 异步与锁竞争）

## 概念与用途

先测量再优化。工具分类：

- CPU 采样：`perf`（Linux）、`samply`（跨平台，Firefox profiler 格式）、Windows 可用 VS Profiler / `samply`（Windows 支持以项目文档为准）。
- 火焰图：`cargo-flamegraph`（生成 SVG，依赖 `perf`/`dtrace`）；Windows 方案以 crate 文档为准。
- 微基准：`criterion`（统计严谨、可回归对比）。
- 堆/内存：`heaptrack`（Linux）、Valgrind Massif（Linux）、`dhat`（跨平台 Rust crate）、`bytehound`（待核实）。
- 分配分析：`dhat` 输出堆分配报告；`tracy` 提供帧/区域级 profiling（需集成）。
- Miri/Sanitizer：不是性能工具，但用于发现 UB/数据竞争，见 [Unsafe 与底层](unsafe-low-level.md)。

本机 Windows 10 + Rust 1.99.1 stable：`perf`/Valgrind/heaptrack 属 Linux 工具；Windows 上优先 `criterion`、`samply`、`dhat`、Visual Studio Profiler。

## 核心 API/配置

安装（需要网络）：

```powershell
cargo install cargo-flamegraph
cargo install samply
cargo install cargo-criterion   # 可选，criterion 作为 dev-dependency 更常见
```

采样与火焰图命令（Linux）：

```bash
cargo flamegraph --bin myapp
perf record --call-graph dwarf ./target/release/myapp
```

Windows：

```powershell
cargo build --release
samply record ./target/release/myapp.exe
```

criterion 基准：

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn bench(c: &mut Criterion) {
    c.bench_function("sum 1000", |b| {
        b.iter(|| (0..1000u64).map(black_box).sum::<u64>())
    });
}

criterion_group!(benches, bench);
criterion_main!(benches);
```

## Cargo.toml 依赖片段

```toml
[dev-dependencies]
criterion = { version = "0.5", features = ["html_reports"] }
dhat = "0.3"

[[bench]]
name = "bench_sum"
harness = false
```

## 可运行示例（中文注释）

```rust
use dhat::{Dhat, DhatAlloc};

// 全局分配器包装：仅在 --features dhat-heap 构建时启用
#[global_allocator]
static ALLOCATOR: DhatAlloc = DhatAlloc;

fn work() {
    let _data: Vec<u8> = Vec::with_capacity(1024 * 1024); // 模拟分配
}

fn main() {
    let _dhat = Dhat::start_heap_profiling(); // Drop 时输出报告
    for _ in 0..100 {
        work();
    }
}
```

> 生产构建不要启用 `dhat`，它带来显著开销；用 feature 隔离：`#[cfg(feature = "dhat-heap")]` 修饰 allocator 定义.

## 常见坑与修复

- 用 `cargo run` 默认 debug 构建做基准会得到错误结论；基准必须 `--release`。
- criterion 中不使用 `black_box` 会被优化掉，测量结果失真。
- 火焰图中的 `(program)` / 内联函数可能缺失符号；release 配置加 `debug = 1` 保留符号。
- `samply` 在 Windows 上的权限/符号支持以项目文档为准；无结果时改用 VS Profiler。
- `dhat` 只统计 Rust 全局分配器经手的分配，不覆盖系统库内部分配。
- 异步服务中 CPU 采样看不到被 `.await` 阻塞的时间；需要结合 tracing span 时长与 tokio-console（待核实版本/配置）。
- 锁竞争表现为线程大量处于等待态，CPU 采样可能“看不到热点”；用 tracing/tokio-console 观察任务状态。
- 微基准隔离环境：关闭后台程序，多次运行看方差，不要只看单次数字。

## 与其他方案对比

| 工具 | 平台 | 用途 |
|---|---|---|
| criterion | 全平台 | 微基准、回归对比 |
| samply | 跨平台 | 采样分析，浏览器可视化 |
| cargo-flamegraph | Linux/Unix 为主 | 火焰图 |
| perf | Linux | 系统级采样/计数器 |
| Valgrind | Linux | 内存错误/Massif |
| heaptrack | Linux | 堆分配追踪 |
| dhat | 全平台 | Rust 堆报告 |
| tracy | 全平台 | 帧级/区域级集成分析 |

- 优化手段见 [性能优化](performance-optimization.md)；并发调试见 [并发](concurrency.md)、[tokio](tokio.md)。

## 官方文档

- https://github.com/bheisler/criterion.rs / https://docs.rs/criterion
- https://github.com/mstange/samply / https://github.com/ferrispulse/flamegraph-rs / https://docs.rs/dhat
- https://perf.wiki.kernel.org/ / https://valgrind.org/ / https://github.com/KDE/heaptrack / https://github.com/wolfpld/tracy
- 相关：[性能优化](performance-optimization.md)、[Unsafe 与底层](unsafe-low-level.md)、[Tokio](tokio.md)
