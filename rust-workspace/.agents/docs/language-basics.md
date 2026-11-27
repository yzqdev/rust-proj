# Rust 语言基础

Rust 是静态类型、编译型、无 GC 的系统编程语言，设计目标是内存安全、并发安全与零成本抽象。编译器通过所有权、借用与生命周期在编译期管理内存，不需要运行时垃圾回收。当前稳定版工具链为 Rust 1.99.1，默认 Edition 为 Rust 2024。

## 语言定位

- **内存安全**：所有权系统 + 借用检查器，无需 GC 即可避免use-after-free、双重释放、数据竞争。
- **零成本抽象**：泛型、trait、迭代器在编译期单态化，运行时开销接近手写代码。
- **编译型**：`rustc` 生成 LLVM IR，由 LLVM 优化并产出目标平台机器码。
- **应用场景**：CLI、Web 后端、数据库/搜索引擎、操作系统组件、嵌入式、WASM、游戏引擎、音视频处理。
- **与 C/C++**：无野指针/未初始化读取的常规风险；无头文件与手动链接的重复声明负担；代价是学习曲线与编译期约束。
- **与 Go**：无 GC 停顿；更细粒度控制内存与并发；但编译速度通常慢于 Go。
- **与 Java**：无虚拟机与 GC；无继承体系，采用 trait/composition；错误用 `Result` 而非异常。

## 变量、常量与数据类型

```rust
fn main() {
    let x = 42;              // 默认不可变，i32
    let mut y = 10;          // 可变绑定
    let y = y + 1;           // 遮蔽（shadowing），可改变类型
    const MAX: u32 = 100;    // 常量，必须标注类型，编译期内联
    static NAME: &str = "rust"; // 静态变量，进程生命周期，'static

    let (a, b) = (1, 2);     // 元组
    let arr = [1, 2, 3];     // 数组，固定长度，栈上
    let slice: &[i32] = &arr[1..]; // 切片，动态长度视图
    println!("{a} {b} {MAX} {NAME} {slice:?}");
}
```

标量类型：`i8/i16/i32/i64/i128/isize`、`u8/u16/u32/u64/u128/usize`、`f32/f64`、`bool`、`char`（4 字节 Unicode 标量）。复合类型：元组、数组、结构体、枚举。

**常见坑**：`usize` 与 `u32` 混用需显式转换；整型字面量默认 `i32`；`as` 转换会截断或回绕，敏感场景用 `TryFrom`/`TryInto`。

## 结构体、枚举与模式匹配

```rust
#[derive(Debug, Clone, PartialEq)]
struct User {
    name: String,
    active: bool,
}

enum Status {
    Active,
    Idle { since: u64 },
    Banned(String),
}

fn describe(status: &Status) -> &'static str {
    match status {
        Status::Active => "active",
        Status::Idle { since } if *since > 0 => "idle with time",
        Status::Idle { .. } => "idle",
        Status::Banned(_reason) => "banned",
    }
}

fn main() {
    let u = User { name: "Ada".into(), active: true };
    println!("{:?} {}", u, describe(&Status::Active));
}
```

`match` 必须穷尽；`if let`/`while let` 用于单模式；`let else` 用于提前返回。Rust 没有 `null`，用 `Option<T>` 表达缺失。

## 控制流、函数与闭包

```rust
fn add(a: i32, b: i32) -> i32 { a + b }

fn main() {
    let f = |x: i32| x * 2;          // 闭包，捕获环境变量
    let mut n = 0;
    for i in 1..=5 {
        n += if i % 2 == 0 { f(i) } else { i };
    }
    let mut i = 0;
    while i < 3 { i += 1; }
    loop { break; }
    println!("{} {}", add(1, 2), n);
}
```

闭包按 `Fn`/`FnMut`/`FnOnce` 分类，分别对应不可变借用、可变借用、移动捕获。迭代器大量使用闭包，见 [高级类型与 Trait](advanced-types.md)。

## 模块、路径与可见性

```rust
mod utils {
    pub fn normalize(s: &str) -> String { s.trim().to_lowercase() }
    mod inner { pub(super) fn helper() {} }
}

use utils::normalize;

fn main() { println!("{}", normalize("  Hi  ")); }
```

- `mod` 定义模块；文件路径：`src/foo.rs` 或 `src/foo/mod.rs`。
- `pub` 公开；`pub(crate)` 仅 crate 内；`pub(super)` 父模块可见。
- `use` 引入路径；`self`/`super`/`crate` 表示相对/父级/crate 根。
- Rust 2024 中 `use` 路径前导 `::` 表示外部 crate；详见 [工具链](toolchain.md) 的 Edition 迁移部分。

## 泛型、trait 与生命周期（摘要）

```rust
trait Summary { fn summarize(&self) -> String; }

struct Pair<T> { left: T, right: T }

impl<T: std::fmt::Display> Summary for Pair<T> {
    fn summarize(&self) -> String { format!("{}, {}", self.left, self.right) }
}

fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}
```

泛型实现零成本复用；trait 定义共享行为；生命周期标注描述引用间的有效期关系。深入内容见 [所有权与内存](ownership-and-memory.md) 与 [高级类型与 Trait](advanced-types.md)。

## 宏、属性与条件编译

```rust
#[cfg(target_os = "windows")]
fn platform() -> &'static str { "windows" }
#[cfg(not(target_os = "windows"))]
fn platform() -> &'static str { "other" }

fn main() {
    println!("{}", platform());
    println!("{}", line!());
}
```

`macro_rules!` 声明宏在编译期展开；过程宏见 [宏与元编程](macros-metaprogramming.md)。`#[cfg(...)]` 按 target/feature 条件编译；`#[test]`、`#[derive(...)]` 是常见属性。

## 常见错误与修复

| 现象 | 原因 | 修复 |
|---|---|---|
| `cannot borrow ... as mutable` | 同时存在不可变与可变借用 | 缩小作用域，使用 NLL 友好写法 |
| `mismatched types: usize / u32` | 索引与长度类型不一致 | 用 `usize` 或 `try_into()` |
| `use of moved value` | 非 Copy 类型被移动 | 传引用、实现 `Clone`、或用 `Rc/Arc` |
| `expected lifetime parameter` | 结构体持有引用 | 加生命周期参数或使用 owning 类型 |
| `the trait bound ... is not satisfied` | 泛型缺少约束 | 在 `impl`/`fn` 上加 `T: Trait` |

## 推荐实践

- 默认 `let`，需要修改时才 `mut`；优先不可变状态。
- 用枚举表达状态空间，避免多个 `bool` 组合出非法状态。
- 小函数 + 明确类型；复杂类型用 `type` 别名提升可读性。
- 公开 API 用 `Result` 返回错误，库代码避免 `panic!` 处理可恢复错误。
- 用 `cargo clippy` 发现惯用法问题；用 `rustfmt` 统一格式。

## 参考

- [The Rust Programming Language](https://doc.rust-lang.org/book/)
- [Rust Reference](https://doc.rust-lang.org/reference/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
