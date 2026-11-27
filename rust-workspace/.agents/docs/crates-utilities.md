# 通用工具 crate（按场景分组）

## 概念与用途

按使用场景归类，避免“大而全”依赖清单：

| 场景 | crate |
|---|---|
| 迭代器增强 | `itertools` |
| 并行计算 | `rayon` |
| 并发原语/通道 | `crossbeam`、`parking_lot`、`dashmap` |
| 全局惰性初始化 | `once_cell`、`lazy_static` |
| 字节与容器 | `bytes`、`smallvec`、`indexmap`、`ahash` |
| 文本与文件 | `regex`、`glob`、`walkdir`、`ignore` |
| 文件事件 | `notify` |
| 标识与时间 | `uuid`、`ulid`、`chrono`、`time`、`rand` |

## 核心 API/配置

- `itertools::Itertools`：`group_by`、`chunks`、`unique`、`join`；与标准迭代器冲突时用 `use itertools::Itertools as _;`。
- `rayon`：`par_iter()` / `into_par_iter()`；只用于 CPU 密集、可独立切分的任务，I/O 密集用 [Tokio](tokio.md)。
- `crossbeam-channel::channel` / `crossbeam_utils::thread::scope`；`crossbeam_epoch` 属进阶无锁原语。
- `parking_lot::{Mutex, RwLock}`：无 poisoning、更小更快；但不可用 `std::sync::Mutex` 的 `lock().unwrap()` 习惯。
- `dashmap::DashMap`：分片并发 HashMap；`iter()` 持有分片锁，回调里避免再次拿同片锁。
- `once_cell::sync::Lazy<T>`：现代方案；`lazy_static::lazy_static!` 是旧方案（前者无需宏）。
- `bytes::Bytes`：引用计数字节缓冲，克隆 O(1)，网络库常用零拷贝载体。
- `smallvec::SmallVec<[T; N]>`：小数组内联，避免小集合堆分配；`indexmap::IndexMap` 保持插入顺序。
- `ahash::AHashMap`：更快哈希，注意不抗哈希洪泛（安全场景需确认威胁模型）。
- `regex::Regex`：编译开销大，用 `once_cell` 缓存；`walkdir` 遍历，`ignore` 自动跳过 `.gitignore`。
- `notify::recommended_watcher`：跨平台文件监控；事件可能重复/合并，需去重。
- `uuid::Uuid::now_v7()`（版本特性待核实当前 API）、`ulid` 生成时间有序 ID；`chrono` 生态广，`time` 更轻且 API 较新。
- `rand::rng()` / `rand::random::<u32>()`；加密用途用 `rand::rngs::OsRng` + `rand_core::RngCore`（不要从版本固定推断）。

## Cargo.toml 依赖片段

```toml
[dependencies]
itertools = "0.14"
rayon = "1"
crossbeam-channel = "0.5"
parking_lot = "0.12"
dashmap = "6"
once_cell = "1"
bytes = "1"
smallvec = "1"
indexmap = "2"
ahash = "0.8"
regex = "1"
walkdir = "2"
ignore = "0.4"
notify = "8"        # 以 docs.rs 为准
uuid = { version = "1", features = ["v4", "serde"] }
ulid = "1"
chrono = { version = "0.4", default-features = false, features = ["clock", "serde"] }
time = "0.3"
rand = "0.8"       # 或 0.9，以 docs.rs 为准
# lazy_static = "1" # 旧项目迁移用
```

## 可运行示例（中文注释）

```rust
use itertools::Itertools;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use rayon::prelude::*;
use regex::Regex;
use std::collections::HashMap;

// 全局缓存已编译的正则，避免每次调用重新编译
static EMAIL_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^[\w.]+@[\w.]+$").unwrap());
static COUNTER: Lazy<Mutex<HashMap<String, usize>>> = Lazy::new(|| Mutex::new(HashMap::new()));

fn main() {
    let words = ["b", "a", "b", "c"];
    let grouped = words.iter().sorted().dedup().join(",");
    println!("去重排序: {grouped}");

    // CPU 密集计算用 rayon 并行迭代器（与 async 任务不同）
    let sum: u64 = (0..10_000u64).into_par_iter().map(|i| i * i).sum();
    println!("平方和: {sum}");

    let email = "user@example.com";
    if EMAIL_RE.is_match(email) {
        COUNTER.lock().entry(email.to_string()).and_modify(|v| *v += 1).or_insert(1);
        println!("有效邮箱: {email}");
    }
}
```

## 常见坑与修复

- `par_iter()` 闭包要求 `Send + Sync`；捕获 `Rc`/`Cell` 会编译失败，改用 `Arc` 或局部变量。
- `parking_lot::Mutex` 没有 poisoning：不能调用 `.unwrap()` 解包中毒错误（没有此方法）。
- `DashMap::iter()` 期间插入可能死锁；收集 key 后分阶段修改。
- `once_cell::sync::Lazy` 初始化闭包 panic 会永久污染该 static；保证初始化无外部依赖失败。
- `regex` 编译代价高且不支持回溯； catastrophic backtracking 不存在，但复杂模式仍慢，可用 `regex::escape` 处理字面量。
- `chrono` 与 `time` 的类型不能互换；同一项目统一一个时间库，序列化边界用 RFC3339 字符串。
- `uuid` 的 `v4`/`v7` feature 未开启时相应构造函数不存在。

## 与其他方案对比

- `once_cell` vs `lazy_static`：宏 vs 普通表达式，新代码优先 `once_cell`。
- `parking_lot` vs `std::sync`：前者无 poison、性能更好，但行为差异（无 `try_lock` 中毒语义）需团队知晓。
- `chrono` vs `time`：`chrono` API 稳定、生态兼容广；`time` 更现代、编译更快。二者混用易引发类型错误。
- `walkdir` vs `ignore`：后者读取 `.gitignore`、隐藏文件规则，适合搜索类工具。
- 并行与异步边界见 [并发](concurrency.md)、[tokio](tokio.md)；数据结构选型见 [性能优化](performance-optimization.md)。

## 官方文档

- https://docs.rs/itertools / https://docs.rs/rayon / https://docs.rs/crossbeam-channel / https://docs.rs/parking_lot / https://docs.rs/dashmap
- https://docs.rs/once_cell / https://docs.rs/bytes / https://docs.rs/smallvec / https://docs.rs/indexmap / https://docs.rs/ahash
- https://docs.rs/regex / https://docs.rs/walkdir / https://docs.rs/ignore / https://docs.rs/notify
- https://docs.rs/uuid / https://docs.rs/ulid / https://docs.rs/chrono / https://docs.rs/time / https://docs.rs/rand
