# 高级类型与 Trait

本文件覆盖 Rust 类型系统的进阶部分：迭代器、转换 trait、智能引用 trait、`Send`/`Sync`、动态分发、关联类型、GAT、HRTB、`PhantomData` 与 Unsafe trait。

## 迭代器与 IntoIterator

```rust
fn main() {
    let sum: i32 = (1..=10)
        .filter(|n| n % 2 == 0)
        .map(|n| n * n)
        .sum();

    let words = vec!["rust", "lang"];
    for w in &words { println!("{w}"); }          // &Vec<T> 的 IntoIterator
    for w in words { println!("{w}"); }           // Vec<T> 的 IntoIterator（移动）
    println!("{sum}");
}
```

迭代器是懒性的；`collect::<Vec<_>>()`、`sum()`、`fold()` 才消费。自定义容器实现 `IntoIterator` 后可直接用于 `for`。

## 转换 trait

| Trait | 用途 | 失败处理 |
|---|---|---|
| `From<T> for U` |  infallible 转换，自动获得 `Into<U>` | 不失败 |
| `TryFrom<T> for U` | 可能失败的转换，自动获得 `TryInto<U>` | `Result<U, E>` |
| `AsRef<T>` | 廉价的 `&T` 视图 | 不失败 |
| `AsMut<T>` | 廉价的 `&mut T` 视图 | 不失败 |
| `Borrow<T>` | 借用抽象（HashMap key 常用） | 不失败 |
| `BorrowMut<T>` | 可变借用抽象 | 不失败 |
| `ToOwned` | `Clone` 的泛化，`Cow` 基础 | 不失败 |

```rust
use std::convert::TryFrom;

let n = u8::try_from(300).expect("300 out of u8 range"); // Err(TryFromIntError)
let s = String::from("hello");
let r: &str = s.as_ref();
```

## Deref、DerefMut 与 Drop

`Deref<Target = T>` 让智能指针像引用一样使用（`*box`、`box.method()`）。解引用强制转换发生在函数参数、方法调用等场景。自定义智能指针时实现 `Deref`，不要为普通结构体滥用。`Drop` 在值离开作用域时自动调用，常用于资源释放。

## Send 与 Sync

- `Send`：类型可以安全地跨线程转移所有权。
- `Sync`：类型的 `&T` 可以安全跨线程共享。
- 大多数类型是 `Send + Sync`；`Rc<T>`、`RefCell<T>` 不是；`Cell<T>` 不是 `Sync`。
- `Arc<Mutex<T>>` 要求 `T: Send` 才能跨线程共享。
- 编译器自动推导；手写 `unsafe impl Send/Sync` 属于 Unsafe 代码，需严格审查。

## Sized、?Sized 与动态分发

```rust
fn generic<T: std::fmt::Display>(x: &T) { println!("{x}"); } // 静态分发，单态化
fn dynamic(x: &dyn std::fmt::Display) { println!("{x}"); }   // 动态分发，vtable

fn unsized(s: &str) -> usize { s.len() } // str 是 ?Sized
```

- `T: Sized` 是泛型默认约束；`T: ?Sized` 放宽约束，常见于 `&T`、`Box<T>`。
- `impl Trait` 静态分发，调用点单态化；`dyn Trait` 动态分发，运行时查 vtable。
- `dyn Trait` 只能调用对象安全（object safe）的方法：无泛型参数、返回类型不含 `Self` 等。

## 关联类型、GAT、HRTB

```rust
trait Container {
    type Item;
    fn get(&self) -> Option<&Self::Item>;
}

trait LendingIterator {
    type Item<'a> where Self: 'a; // GAT：允许借用 self 的关联类型
    fn next(&mut self) -> Option<Self::Item<'_>>;
}

fn call_with_str<F>(f: F) where F: for<'a> Fn(&'a str) -> &'a str { // HRTB
    let s = String::from("hi");
    let _ = f(&s);
}
```

关联类型让一个 trait 对每个实现只指定一种类型，适合 Iterator、IntoIterator 等。GAT 让关联类型带生命周期，适合“借出”数据的容器/迭代器；属于进阶特性，注意 Stable 支持范围。HRTB（`for<'a>`）表达“对所有生命周期成立”的约束，常用于回调。

## PhantomData

`PhantomData<T>` 是零大小标记，用于告诉编译器“逻辑上拥有 T”以满足类型检查：

- 泛型参数未使用但影响 drop check 或方差；
- 标记裸指针的所有权方向（`PhantomData<*const T>` / `PhantomData<&'a T>`）；
- 让 `Send`/`Sync` 推导符合预期。

## Unsafe Trait 与原始指针（摘要）

`unsafe trait` 实现者必须维护额外不变量，例如 `Send`/`Sync`、`GlobalAlloc`。原始指针 `*const T` / `*mut T` 解引用需要 `unsafe`。详见 [Unsafe 与底层优化](unsafe-low-level.md) 与 [FFI](ffi.md)。

## 常见坑与选型

| 场景 | 推荐 | 原因 |
|---|---|---|
| 性能敏感的多态 | `impl Trait` / 泛型 | 单态化，无 vtable |
| 异构集合、插件 | `dyn Trait` | 统一类型，运行时分发 |
| 容器元素类型固定 | 关联类型 | API 更清晰 |
| 借出容器内数据 | GAT | 生命周期可表达 |
| 回调接受任意生命周期切片 | HRTB | 避免生命周期泄漏 |

## 参考

- [Rust Reference: Traits](https://doc.rust-lang.org/reference/items/traits.html)
- [Rustonomicon: Send and Sync](https://doc.rust-lang.org/nomicon/send-and-sync.html)
- [std::iter::Iterator](https://doc.rust-lang.org/std/iter/trait.Iterator.html)
