# 异步编程基础

Rust 的异步模型基于 `Future` trait：异步函数被编译器转换为状态机，只有在 Runtime 轮询（`poll`）时才推进。`async`/`await` 是语法糖，不会自动创建线程。

## Future 模型

```rust
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

// Future 核心签名（简化）：
// trait Future {
//     type Output;
//     fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
// }
```

- `Poll::Pending`：尚未完成，需通过 `Waker` 在就绪时再次调度。
- `Poll::Ready(value)`：完成并返回结果。
- `Pin<&mut Self>`：保证 Future 在内存中不被移动（自引用状态机需要）。
- `Context` 携带 `Waker`；`Executor` 负责反复 poll Future。

```rust
use std::future::Future;

async fn fetch() -> i32 { 42 }

fn main() {
    let fut = fetch();            // 仅创建状态机，不执行
    let _ = Box::pin(fut);        // 固定到堆，供 executor 轮询
}
```

实际项目使用 Tokio 等 Runtime 驱动 Future，见 [Tokio](tokio.md)。

## async/await 与状态机

```rust
async fn load(id: u32) -> Result<String, String> {
    if id == 0 { return Err("bad id".into()); }
    Ok(format!("user-{id}"))
}

async fn pipeline() -> Result<(), String> {
    let a = load(1).await?;
    let b = load(2).await?;
    println!("{a} {b}");
    Ok(())
}
```

`.await` 让出控制权：如果内部 Future 返回 `Pending`，当前任务挂起，Runtime 可运行其他任务。异步函数本身是懒性的，被调用时不执行。

## Send Future 与非 Send Future

- `Send` Future：可跨线程调度，Tokio `spawn` 要求 `Send + 'static`。
- 非 `Send` Future：持有 `Rc`、`RefCell` 等单线程类型，只能在本地执行（`tokio::task::spawn_local`）。
- `async move`：把捕获的变量所有权移入 Future，常用于 `spawn`，避免生命周期问题。

```rust
// tokio::spawn(async move { ... }) 要求闭包是 Send + 'static
```

## async Trait

Rust 稳定版中 `async fn in trait` 可用，但动态分发与对象安全仍有限制。库开发常用 `async-trait` crate 将 async 方法转换为 `Pin<Box<dyn Future + Send>>`：

```toml
[dependencies]
async-trait = "0.1"
```

```rust
#[async_trait::async_trait]
trait Repository {
    async fn find(&self, id: u64) -> Option<String>;
}
```

选型：静态分发用原生 `async fn in trait`；需要 `dyn Trait` 时用 `async-trait` 或手写 `Pin<Box<Future>>`。

## 错误处理与取消

- 异步函数返回 `Result<T, E>`，用 `?` 传播；`anyhow` 同样适用。
- 任务取消通常通过 drop Future、`tokio::select!` 分支、`CancellationToken` 实现。
- drop Future 会触发其中已创建资源的析构；需要在取消时清理的资源应实现 `Drop` 或显式 finally 逻辑。

## 同步与异步混用

| 场景 | 做法 |
|---|---|
| async 中调用阻塞 IO | 用 `tokio::task::spawn_blocking` 或异步库 |
| async 中持锁跨 `.await` | 避免；优先 `tokio::sync::Mutex` 或缩短临界区 |
| 同步函数调用 async | 创建 Runtime 并 `block_on`，避免在已有 Runtime 内嵌套 |
| CPU 密集任务 | 用 `rayon` 或 `spawn_blocking` |

## 常见坑

| 现象 | 原因 | 修复 |
|---|---|---|
| async 函数“没执行” | 忘记 `.await` 或没有 Runtime | 加 `.await`，用 `#[tokio::main]` |
| `future is not Send` | 捕获了 `Rc`/`RefCell` 或跨 `.await` 持有非 Send | 改用 `Arc<Mutex<_>>` 或本地任务 |
| 死锁/卡住 | 在 async 中持有 `std::sync::Mutex` 跨 `.await` | 改用 `tokio::sync::Mutex` 或缩小锁范围 |
| 任务被取消后状态不一致 | 未处理 drop/cancel | 用 select 分支清理或状态机设计 |

## 参考

- [Rust Async Book](https://rust-lang.github.io/async-book/)
- [std::future::Future](https://doc.rust-lang.org/std/future/trait.Future.html)
- [Tokio 教程](https://tokio.rs/tokio/tutorial)
