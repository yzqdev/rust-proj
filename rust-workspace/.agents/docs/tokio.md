# Tokio

Tokio 是 Rust 最主流的异步 Runtime，提供任务调度、异步 IO、定时器、同步原语和网络组件。它与 `async`/`await` 配合，把大量并发任务复用到少量线程上。

## 快速开始

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

```rust
#[tokio::main]
async fn main() {
    println!("hello tokio");
}
```

`#[tokio::main]` 展开为创建 Runtime 并 `block_on` 主 Future。生产项目建议按功能裁剪 features（如 `rt-multi-thread`、`macros`、`net`、`sync`、`time`、`fs`），避免依赖膨胀。

## 任务与调度

```rust
use tokio::task::JoinSet;

#[tokio::main]
async fn main() {
    let mut set = JoinSet::new();
    for i in 0..3 {
        set.spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            i * 2
        });
    }
    while let Some(res) = set.join_next().await {
        println!("{:?}", res.unwrap());
    }
}
```

- `tokio::spawn(async move { ... })`：创建任务，返回 `JoinHandle`；要求 `Future: Send + 'static`。
- `JoinSet`：统一管理一组任务，支持逐个 join 和批量 abort。
- `spawn_blocking`：执行阻塞/CPU 密集代码，避免阻塞异步 worker。
- `spawn_local`：运行非 Send 本地任务（需 `LocalSet`）。

Runtime 类型：`current_thread`（单线程，轻量）、`multi_thread`（默认，work-stealing）。通过 `#[tokio::main(flavor = "current_thread")]` 切换。

## 组合器

```rust
use tokio::time::{sleep, timeout, Duration};

async fn work() -> u32 { sleep(Duration::from_millis(10)).await; 42 }

#[tokio::main]
async fn main() {
    let (a, b) = tokio::join!(work(), work());
    let result = timeout(Duration::from_millis(100), work()).await;
    println!("{a} {b} {result:?}");
}
```

- `join!`：并发等待多个 Future（同一任务内）。
- `try_join!`：任一返回 Err 即提前返回。
- `select!`：多个分支就绪竞争，常用于超时与取消。
- `sleep`、`interval`、`timeout`：定时器，不能阻塞线程。
- `tokio::time::Instant`：与 tokio 计时配合的单调时钟。

## 通道与同步

| 类型 | 用途 |
|---|---|
| `mpsc` | 多生产者单消费者，任务间消息传递 |
| `oneshot` | 一次性响应，常用于请求/回复 |
| `broadcast` | 多消费者广播，值需 `Clone` |
| `watch` | 状态订阅，保留最新值 |
| `Semaphore` | 限制并发数量 |
| `Notify` | 通知等待任务 |
| `Mutex` / `RwLock` | 异步锁，等待时不阻塞线程 |
| `CancellationToken`（tokio-util） | 任务取消信号 |

```rust
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel(32);
    tokio::spawn(async move {
        for i in 0..3 { tx.send(i).await.unwrap(); }
    });
    while let Some(v) = rx.recv().await { println!("{v}"); }
}
```

## 异步 IO 与网络

```rust
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    loop {
        let (mut socket, _) = listener.accept().await?;
        tokio::spawn(async move {
            let mut buf = [0; 1024];
            if let Ok(n) = socket.read(&mut buf).await {
                let _ = socket.write_all(&buf[..n]).await;
            }
        });
    }
}
```

相关模块：`tokio::net`（Tcp/Udp/Unix socket）、`tokio::io`（AsyncRead/AsyncWrite/BufReader）、`tokio::fs`（异步文件操作）、`tokio::process`（异步子进程）。

## 背压与并发限制

- `mpsc::channel(capacity)` 的容量提供背压：满了 `send().await` 挂起。
- `Semaphore` 限制同时访问的任务数；适合数据库连接、外部 API 限流。
- 任务无限 `spawn` 会积压；用 `JoinSet` + `Semaphore` 或缓冲通道控制。
- 持锁跨 `.await` 容易放大锁竞争；优先缩短临界区或使用消息传递。

## 常见坑

| 现象 | 原因 | 修复 |
|---|---|---|
| `there is no reactor running` | Future 没在 Runtime 内执行 | 用 `#[tokio::main]` / `Runtime::block_on` |
| `future is not Send` | 捕获非 Send 类型或跨 await 持锁 | 使用 `Arc<Mutex<_>>`、避免持锁 await |
| 阻塞 worker | async 中执行同步 IO 或 CPU 密集 | `spawn_blocking` 或 rayon |
| 任务泄漏 | 未 abort 长期任务 | `JoinSet::abort_all` 或 CancellationToken |
| 混用运行时 | async-std 与 tokio 混用 | 统一 Runtime |

## 参考

- [Tokio 官网与教程](https://tokio.rs/)
- [tokio docs.rs](https://docs.rs/tokio)
- [Tokio 示例仓库](https://github.com/tokio-rs/tokio/tree/master/examples)
