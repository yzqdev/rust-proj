# 所有权与内存管理

所有权（ownership）是 Rust 区别于 GC 语言的核心机制：每个值有唯一所有者，所有者离开作用域时值被释放。借用（borrowing）允许临时访问而不转移所有权，借用检查器在编译期保证引用始终有效。

## 核心规则

1. 每个值有且仅有一个所有者。
2. 所有者离开作用域，值被 `drop`。
3. 所有权可通过移动（move）转移；转移后原变量不可用。
4. 借用分为不可变引用 `&T` 与可变引用 `&mut T`；同一时刻允许多个不可变引用，或一个可变引用，不能同时存在两者。
5. 引用不能悬垂：被引用值必须比引用活得更久。

```rust
fn main() {
    let s = String::from("hello");
    let len = calculate_length(&s); // 借用，不转移所有权
    println!("{s} len={len}");

    let moved = s;                  // move：s 不再可用
    println!("{moved}");
} // moved 离开作用域，释放堆内存

fn calculate_length(s: &String) -> usize { s.len() }
```

## Copy 与 Clone

- `Copy`：按位复制，移动后原值仍可用。整数、浮点、`bool`、`char`、不可变引用实现 `Copy`。
- `Clone`：显式 `.clone()`，可能分配堆内存。`String`、`Vec<T>` 等实现 `Clone` 但不是 `Copy`。
- 自定义类型仅在所有字段都 `Copy` 时才能 `#[derive(Copy, Clone)]`。

```rust
#[derive(Clone, Copy, Debug)]
struct Point { x: i32, y: i32 }

fn main() {
    let p = Point { x: 1, y: 2 };
    let q = p; // Copy
    println!("{:?} {:?}", p, q);
}
```

**常见坑**：为绕过借用检查器而到处 `.clone()`。优先传引用、拆分作用域、使用 `Cow<T>` 按需复制。

## 生命周期

生命周期描述引用的有效期，不是值本身的存活时间。绝大多数场景由编译器自动推导（生命周期省略）。

```rust
// 两个输入引用，一个输出引用：输出必须绑定到同一个生命周期
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

#[derive(Debug)]
struct Excerpt<'a> {
    text: &'a str,
}

impl<'a> Excerpt<'a> {
    fn new(text: &'a str) -> Self { Self { text } }
}
```

省略规则（简化）：每个引用参数获得独立生命周期；只有一个输入生命周期时赋给输出；方法调用中 `&self` 的生命周期赋给输出。静态生命周期 `'static` 表示引用可存活到程序结束，如字符串字面量。

NLL（Non-Lexical Lifetimes）让借用检查按实际使用位置而非词法块判断：

```rust
let mut v = vec![1, 2, 3];
let first = &v[0];   // 不可变借用
println!("{first}"); // 最后一次使用
v.push(4);           // NLL：借用已结束，允许可变借用
```

## 栈与堆

- 栈：固定大小、LIFO、分配快；局部变量、指针、Copy 类型通常在栈上。
- 堆：动态大小、分配成本高；`String`、`Vec<T>`、`Box<T>` 的数据在堆上，句柄在栈上。
- 内存布局：`Vec<T>` 是三元组（ptr, len, capacity）；`String` 类似；`Box<T>` 是单指针。

## 智能指针

| 类型 | 用途 | 线程安全 | 特点 |
|---|---|---|---|
| `Box<T>` | 堆分配单所有权 | 随 T | 大小已知，递归类型必需 |
| `Rc<T>` | 单线程多所有权引用计数 | 否 | 引用计数有开销 |
| `Arc<T>` | 多线程多所有权 | 是 | 原子引用计数 |
| `Cell<T>` | 单线程内部可变性（Copy 类型） | 否 | 无运行时检查 |
| `RefCell<T>` | 单线程内部可变性 | 否 | 运行时借用检查，可能 panic |
| `Mutex<T>` | 多线程互斥 | 是 | 阻塞锁，可能中毒 |
| `RwLock<T>` | 多读单写 | 是 | 读并发、写独占 |
| `Weak<T>` | 打破 `Rc/Arc` 循环 | 随 T | 不增加强引用计数 |
| `Pin<T>` | 固定内存位置 | 随 T | 异步 `Future` 核心 |
| `Cow<'a, T>` | 按需借用/拥有 | 随 T | 减少不必要分配 |

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

fn main() {
    let leaf = Rc::new(Node {
        value: 3,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });
    *leaf.parent.borrow_mut() = Rc::downgrade(&leaf); // 弱引用不增加计数
    println!("strong={}", Rc::strong_count(&leaf));
}
```

`Rc<T>`/`Arc<T>` 循环引用会导致内存泄漏；用 `Weak<T>` 从子节点回指父节点。详见 [Unsafe 与底层优化](unsafe-low-level.md) 中的 `Pin`/内部可变性细节。

## 内部可变性与 `Drop`

- 内部可变性：`RefCell<T>`、`Cell<T>`、`Mutex<T>` 允许在 `&T` 下修改内部值；`RefCell` 在运行时检查借用规则，违反时 panic。
- `Drop`：值离开作用域自动调用；可用于释放资源（文件句柄、锁、socket）。`Drop::drop` 不能手动调用，编译器保证调用一次。
- 析构顺序：后声明的先释放；结构体字段按声明顺序释放。

## 常见错误与修复

| 现象 | 原因 | 修复 |
|---|---|---|
| `borrow of moved value` | 非 Copy 值被移动后继续使用 | 传 `&T`、返回引用或 `.clone()` |
| `cannot borrow as mutable more than once` | 同时存在多个 `&mut` | 拆分作用域、逐项迭代 |
| `borrowed value does not live long enough` | 返回局部变量的引用 | 返回拥有值（`String`）或加生命周期参数 |
| 循环引用导致内存泄漏 | `Rc/Arc` 双向强引用 | 一侧改为 `Weak<T>` |
| `RefCell` 运行时 panic | 已有借用时再次借用 | 缩短 `borrow()` 生命周期，必要时重构 |

## 推荐实践

- 函数参数优先 `&T` / `&mut T`；返回新值优先拥有类型。
- 生命周期参数尽量省略；仅在编译器要求时显式标注。
- 共享只读用 `Rc/Arc`，共享可变用 `Arc<Mutex<T>>` 或 `RwLock<T>`。
- 对性能敏感路径避免 `RefCell` 运行时借用检查；用结构化设计消除循环引用。

## 参考

- [Rust Book: Ownership](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html)
- [Rustonomicon](https://doc.rust-lang.org/nomicon/)
- [std::cell](https://doc.rust-lang.org/std/cell/)
