# Rust 标准库

标准库（`std`）提供跨平台的核心 API：集合、字符串、IO、时间、线程与同步、进程、环境、路径、网络、格式化、错误、指针与切片等。本文按模块给出常用 API、典型场景与代码示例；更细的第三方生态见 [Crate 索引](crates-index.md)。

## 集合类型

| 类型 | 特点 | 适用场景 |
|---|---|---|
| `Vec<T>` | 连续内存，O(1) 索引 | 通用动态数组 |
| `VecDeque<T>` | 双端队列 | 队列/滑动窗口 |
| `LinkedList<T>` | 双向链表 | 频繁中间插入（较少用） |
| `HashMap<K,V>` | 哈希，平均 O(1) | 无序键值查询 |
| `HashSet<T>` | 哈希集合 | 去重、成员判断 |
| `BTreeMap<K,V>` | 有序红黑树，O(log n) | 需要排序/范围查询 |
| `BTreeSet<T>` | 有序集合 | 有序去重 |
| `BinaryHeap<T>` | 最大堆 | 优先队列 |

```rust
use std::collections::{HashMap, HashSet, BTreeMap, BinaryHeap};

fn main() {
    let mut map = HashMap::new();
    map.insert("alice", 10);
    let score = map.get("alice").copied().unwrap_or(0);

    let mut unique = HashSet::new();
    unique.insert(1);
    unique.insert(1); // 去重

    let mut ordered = BTreeMap::new();
    ordered.insert(2, "b");
    ordered.insert(1, "a");
    let keys: Vec<_> = ordered.keys().copied().collect(); // [1, 2]

    let mut heap = BinaryHeap::new();
    heap.push(3); heap.push(1); heap.push(5);
    assert_eq!(heap.pop(), Some(5));
    println!("{score} {:?} {:?}", unique, keys);
}
```

容量优化：`Vec::with_capacity(n)`、`HashMap::with_capacity(n)` 减少重分配。

## 字符串与文本

- `String`：可增长 UTF-8 字符串；`&str`：字符串切片（视图）。
- `OsString`/`OsStr`：平台原生字符串，处理非 UTF-8 路径/参数。
- `CString`/`CStr`：C ABI 字符串，用于 FFI（见 [FFI](ffi.md)）。
- `format!`/`println!`/`write!`：格式化宏；`std::fmt` 提供 `Display`/`Debug`。
- 切片注意 UTF-8 边界：`&s[0..1]` 可能在多字节字符处 panic。

```rust
fn main() {
    let s = String::from("Rust 语言");
    for (i, ch) in s.chars().enumerate() { println!("{i}: {ch}"); }
    let joined = ["a", "b"].join("-");
    let patterned = format!("{}:{}", "key", 42);
    println!("{joined} {patterned}");
}
```

正则生态用 `regex` crate，见 [常用工具类库](crates-utilities.md)。

## 文件与 IO

```rust
use std::fs::{self, File};
use std::io::{BufRead, BufReader, BufWriter, Write};

fn main() -> std::io::Result<()> {
    fs::create_dir_all("tmp")?;
    let mut w = BufWriter::new(File::create("tmp/demo.txt")?);
    writeln!(w, "hello")?;
    drop(w); // 刷新缓冲

    let r = BufReader::new(File::open("tmp/demo.txt")?);
    for line in r.lines() { println!("{}", line?); }
    Ok(())
}
```

核心 trait：`Read`、`Write`、`Seek`、`BufRead`。`std::fs` 提供 `read_to_string`、`write`、`copy`、`remove_file`、`create_dir_all`、`metadata`、`read_dir`。临时文件用 `tempfile` crate（见 [常用工具类库](crates-utilities.md)）。

## 时间与并发

```rust
use std::time::{Duration, Instant};
use std::thread;
use std::sync::{mpsc, Arc, Mutex};

fn main() {
    let start = Instant::now();
    let (tx, rx) = mpsc::channel();
    let counter = Arc::new(Mutex::new(0));

    for i in 0..3 {
        let tx = tx.clone();
        let c = Arc::clone(&counter);
        thread::spawn(move || {
            *c.lock().unwrap() += 1;
            tx.send(i).unwrap();
        });
    }
    drop(tx);
    let values: Vec<_> = rx.iter().collect();
    println!("{values:?} count={} elapsed={:?}", *counter.lock().unwrap(), start.elapsed());
}
```

- `std::time`：Duration、Instant（单调时钟）、SystemTime（系统时间）。
- `std::thread`：线程创建、`join`、`sleep`、`spawn`。
- `std::sync`：Mutex、RwLock、Condvar、OnceLock、LazyLock、Barrier、Arc。
- `std::sync::atomic`：原子类型与内存顺序，见 [并发编程](concurrency.md)。

## 其他常用模块

| 模块 | 用途 |
|---|---|
| `std::env` | 环境变量、命令行参数、当前目录 |
| `std::process` | 子进程、退出码、Command |
| `std::path` | `Path`/`PathBuf`，跨平台路径处理 |
| `std::net` | TcpListener/TcpStream/UdpSocket（阻塞 IO） |
| `std::fmt` | 格式化、Display/Debug |
| `std::error` | Error trait 与错误源 |
| `std::any` | `TypeId`、`Any` 动态类型检查 |
| `std::mem` | `size_of`、`swap`、`take`、`replace`、`ManuallyDrop` |
| `std::ptr` | 裸指针、`NonNull` |
| `std::slice` | 切片操作与排序 |
| `std::cell` | Cell/RefCell 内部可变性 |
| `std::borrow` | Cow、Borrow |
| `std::marker` | PhantomData、Send/Sync |
| `std::future` | Future trait |
| `std::task` | Context/Waker/Poll（异步底层） |
| `std::panic` | panic 钩子、catch_unwind |

```rust
use std::path::PathBuf;

fn main() {
    let p = PathBuf::from("data").join("config.toml");
    println!("exists={} display={}", p.exists(), p.display());
}
```

## 常见坑

| 现象 | 原因 | 修复 |
|---|---|---|
| 字符串切片 panic | 切在 UTF-8 字符中间 | 用 `chars()` 或 `get(..)` |
| `lock().unwrap()` 失败 | Mutex 中毒 | 处理 `PoisonError` 或避免 panic 临界区 |
| 文件未刷新导致内容缺失 | `BufWriter` 未 drop/flush | `flush()` 或显式 `drop` |
| 路径拼接错误 | 手动拼字符串 | 使用 `Path::join` |
| `Instant` 与 `SystemTime` 混用 | 前者单调、后者可回拨 | 计时用 Instant |

## 参考

- [Rust Standard Library](https://doc.rust-lang.org/std/)
- [std::collections](https://doc.rust-lang.org/std/collections/)
- [std::io](https://doc.rust-lang.org/std/io/)
