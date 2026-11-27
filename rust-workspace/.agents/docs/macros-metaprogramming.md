# 宏与元编程

Rust 宏在编译期展开，用于减少重复代码、实现派生 trait、构建 DSL 和生成 API 绑定。宏分为声明宏（`macro_rules!`）与过程宏（derive / attribute / function-like）。

## 声明宏 macro_rules!

```rust
macro_rules! vec_of {
    ($($x:expr),* $(,)?) => {
        vec![$($x),*]
    };
}

fn main() {
    let v = vec_of![1, 2, 3,];
    println!("{v:?}");
}
```

- 匹配器：`$x:expr`、`$t:ty`、`$i:ident`、`$($x:expr),*` 重复模式。
- 分隔符：`()`、`[]`、`{}`，调用时可任选但定义需一致。
- 递归宏适合树形结构；注意展开深度与错误信息可读性。
- 调试展开：`cargo expand`（需要安装）。

## 过程宏

```toml
[lib]
proc-macro = true

[dependencies]
proc-macro2 = "1"
quote = "1"
syn = { version = "2", features = ["full", "extra-traits"] }
```

三种形式：

| 类型 | 用法 | 典型场景 |
|---|---|---|
| Derive Macro | `#[derive(MyTrait)]` | serde、thiserror |
| Attribute Macro | `#[my_attr]` | tokio::main、路由注册 |
| Function-like Macro | `my_macro!(...)` | 自定义 DSL |

```rust
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};

#[proc_macro_derive(Hello)]
pub fn derive_hello(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;
    let expanded = quote! {
        impl #name {
            pub fn hello() -> &'static str { stringify!(#name) }
        }
    };
    expanded.into()
}
```

`syn` 解析 Rust 语法树，`quote` 生成 token stream，`proc-macro2` 提供稳定抽象。复杂宏用 `darling` 解析属性参数。

## 宏在生态中的应用

- serde derive：根据字段与属性生成序列化代码。
- thiserror：生成 `Display` 与 `Error` 实现。
- axum/actix：属性宏注册路由与提取器。
- tokio::main：把 async main 包装为 Runtime 启动代码。

## 常见坑

| 现象 | 原因 | 修复 |
|---|---|---|
| 宏展开后类型错误 | token 拼接错误或 hygiene 问题 | 用 `cargo expand` 查看展开 |
| 递归宏栈溢出 | 展开深度过大 | 改为迭代或限制输入 |
| derive 不支持某字段类型 | 属性缺失或 trait bound 未生成 | 添加 `#[serde(...)]` 等属性 |
| 过程宏编译失败 | `proc-macro = true` 缺失 | 检查 Cargo.toml 的 `[lib]` |
| 错误信息难懂 | 宏未生成良好 span | 用 `quote_spanned!` 保留源位置 |

## 编译器生态

- `rustc`：编译与诊断；`-Zunpretty=expanded` 查看展开（nightly）。
- `rust-analyzer`：IDE 语言服务，支持补全、跳转、重构。
- `cargo expand`：展开宏，调试宏问题。
- MIR / LLVM IR：编译器中间表示，优化与底层分析用。

## 参考

- [Rust Book: Macros](https://doc.rust-lang.org/book/ch19-06-macros.html)
- [syn docs](https://docs.rs/syn)
- [quote docs](https://docs.rs/quote)
