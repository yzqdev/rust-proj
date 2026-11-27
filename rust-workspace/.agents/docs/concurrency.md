# 并发编程

Rust 同时支持同步并发（线程、锁、消息传递）与异步并发（Future + Runtime）。两者解决的问题不同：线程适合 CPU 密集与阻塞 IO，异步适合高并发 IO；混用时需明确边界。

## 线程模型

```rust
use std::thread;

fn main() {
    let handles: Vec<_> = (0..4)
        .map(|i| thread::spawn(move || i * 2))
        .collect();
    for h in handles {
        println!("{:?}", h.join().unwrap());
    }
}
```

- `thread::spawn` 创建 OS 线程；`JoinHandle::join` 等待结果。
- 线程池通过 `rayon`、`threadpool` 等库管理，避免频繁创建线程。
- 线程间共享用 `Arc<T>`，可变共享用 `Arc<Mutex<T>>` 或 `Arc<RwLock<T>>`。

## 消息传递

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || tx.send("done").unwrap());
    println!("{}", rx.recv().unwrap());
}
```

`mpsc` 适合单消费者；`crossbeam::channel` 支持多生产者多消费者与 select，见 [常用工具类库](crates-utilities.md)。异步场景用 `tokio::sync::mpsc`，见 [Tokio](tokio.md)。

## 共享状态与锁

- `Mutex<T>`：互斥锁，同一时刻一个写者； poison 机制在 panic 后标记锁中毒。
- `RwLock<T>`：读并发、写独占；读多写少场景优于 Mutex。
- `parking_lot::Mutex/RwLock`：无 poison、通常更快，API 略有差异。
- `dashmap`：分片并发 HashMap，读多写多场景替代 `Mutex<HashMap>`。

死锁常见模式：多个锁的获取顺序不一致、持锁调用可能回调的代码、持锁跨 `.await`。修复方式：固定锁顺序、缩小临界区、使用 `try_lock` 超时、消息传递替代共享状态。

## 原子操作与内存顺序

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn main() {
    let counter = AtomicUsize::new(0);
    let handles: Vec<_> = (0..4).map(|_| {
        let c = &counter;
        thread::spawn(move || { for _ in 0..1000 { c.fetch_add(1, Ordering::Relaxed); } })
    }).collect();
    for h in handles { h.join().unwrap(); }
    println!("{}", counter.load(Ordering::Relaxed));
}
```

内存顺序：`Relaxed`（只保证原子性）、`Acquire`/`Release`（读写同步关系）、`SeqCst`（全局顺序，最强）。默认用 `SeqCst` 或 `AcqRel`，只有在证明正确性后才放宽。详见 [Unsafe 与底层优化](unsafe-low-level.md)。

## 无锁编程与 Work Stealing

- 无锁结构（lock-free）通过 CAS 实现，复杂且容易出现 ABA 问题；优先使用成熟 crate（`crossbeam`、`dashmap`）。
- Work Stealing：Tokio runtime 与 rayon 都使用该策略，空闲线程从其他线程队列偷任务，提高 CPU 利用率。
- `crossbeam-epoch` / `crossbeam-utils` 提供安全回收机制，不推荐自行实现。

## 并行计算（rayon）

```rust
use rayon::prelude::*;

fn main() {
    let sum: u64 = (1..=10_000u64)
        .into_par_iter()
        .map(|x| x * x)
        .sum();
    println!("{sum}");
}
```

rayon 的 `par_iter()` 把迭代器并行化，适合数据并行；`join()` 表达分治任务；`ThreadPoolBuilder` 控制线程数。详见 [常用工具类库](crates-utilities.md)。

## 同步并发 vs 异步并发

| 维度 | 同步线程 | 异步任务 |
|---|---|---|
| 调度 | OS 线程 | Runtime 用户态调度 |
| 开销 | 高（栈、上下文切换） | 低 |
| 适合 | CPU 密集、阻塞 IO | 高并发 IO |
| 阻塞影响 | 阻塞单线程 | 阻塞 worker（需 spawn_blocking） |
| 典型库 | std::thread、rayon、crossbeam | tokio、async-std |

## 常见坑

| 现象 | 原因 | 修复 |
|---|---|---|
| 数据竞争 | 多线程无同步访问 | 使用 Mutex/atomic/Arc |
| 死锁 | 锁顺序不一致或持锁等待 | 固定顺序、缩短临界区 |
| 原子计数结果不一致 | 内存顺序使用错误 | 使用 SeqCst 或正确的 AcqRel 配对 |
| async 中卡住 | 在 Future 中做阻塞操作 | `spawn_blocking` 或 rayon |
| 过度并行反而变慢 | 任务粒度过细或线程过多 | 批量处理、限制线程数 |

## 参考

- [Rust Book: Fearless Concurrency](https://doc.rust-lang.org/book/ch16-00-concurrency.html)
- [crossbeam docs](https://docs.rs/crossbeam)
- [rayon docs](https://docs.rs/rayon)
