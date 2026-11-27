# 错误处理

Rust 将可恢复错误与不可恢复错误分开：可恢复错误用 `Result<T, E>`，程序无法继续的状态用 `panic!`。`Option<T>` 表示值可能不存在。

## Option 与 Result

```rust
fn find_user(id: u32) -> Option<String> {
    (id == 1).then(|| "Ada".to_string())
}

fn parse_port(s: &str) -> Result<u16, std::num::ParseIntError> {
    s.parse::<u16>()
}

fn main() {
    let name = find_user(1).unwrap_or_else(|| "guest".to_string());
    let port = match parse_port("8080") {
        Ok(p) => p,
        Err(e) => { eprintln!("invalid port: {e}"); 80 }
    };
    println!("{name}:{port}");
}
```

常用组合子：`map`、`and_then`、`or_else`、`ok_or`、`ok_or_else`、`filter`、`flatten`。`?` 运算符在 `Option`/`Result` 中提前返回，要求函数返回兼容类型。

## ? 运算符与传播

```rust
use std::fs;
use std::io;

fn read_config() -> Result<String, io::Error> {
    let text = fs::read_to_string("config.toml")?; // 出错时自动 return Err
    Ok(text.trim().to_string())
}
```

`?` 会调用 `From::from` 做错误转换：函数返回 `Result<T, E2>` 时，`?` 可将 `Result<U, E1>` 的 `E1` 转为 `E2`（需要 `E2: From<E1>`）。

## panic!、unwrap 与 expect

- `panic!`：展开或终止栈，用于不可恢复错误、断言失败、测试。
- `unwrap()` / `expect("msg")`：快捷解包，失败时 panic。适合示例、测试、确定不会失败的场景。
- 库代码与生产路径避免对外部输入使用 `unwrap`；允许在内部不变量明确处使用 `expect` 并写明原因。

```rust
let v = vec![1, 2, 3];
assert_eq!(v[0], 1);     // 索引越界会 panic
let first = v.first().expect("vector initialized with 3 elements");
```

## 自定义错误类型

```rust
use std::fmt;

#[derive(Debug)]
enum AppError {
    Io(std::io::Error),
    InvalidConfig(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Io(e) => write!(f, "IO error: {e}"),
            AppError::InvalidConfig(msg) => write!(f, "invalid config: {msg}"),
        }
    }
}

impl std::error::Error for AppError {}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self { AppError::Io(e) }
}
```

`Display` 提供用户可读信息，`Debug` 用于诊断，`Error` trait 让错误可与其他库互操作。

## anyhow 与 thiserror

```toml
[dependencies]
anyhow = "1"
thiserror = "2"
```

- `anyhow::Result<T>`：应用侧通用错误容器，支持 `.context("...")` 添加上下文。
- `thiserror`：库侧派生宏，自动生成 `Display` 与 `Error` 实现。

```rust
use anyhow::{Context, Result};

fn load(path: &str) -> Result<String> {
    std::fs::read_to_string(path)
        .with_context(|| format!("failed to read {path}"))
}

fn main() {
    if let Err(e) = load("missing.toml") {
        eprintln!("{e:?}"); // 用 {:?} 输出完整上下文链
    }
}
```

选型：库用 `thiserror` 定义稳定错误类型；应用用 `anyhow` 聚合与传递；需要彩色链与钩子时用 `eyre`/`color-eyre`（见 [错误处理与日志 Crate](crates-logging-errors.md)）。

## 错误传播原则

1. 在错误产生处补充上下文（文件路径、用户 ID、操作名）。
2. 每层只 adding 自己知道的信息，不吞掉根因。
3. 不要在库里 `panic!` 处理可恢复错误。
4. 用错误枚举表达可匹配的分支；用 `anyhow` 表达不关心具体类型的应用错误。
5. 边界层（CLI main、HTTP handler、任务入口）统一打印或转换为用户可见响应。

## 常见坑

| 现象 | 原因 | 修复 |
|---|---|---|
| `?` 无法转换错误 | 缺少 `From<E1> for E2` | 实现 `From` 或改用 `anyhow::Result` |
| 上下文丢失 | 直接用 `map_err(|_| ...)` 丢弃源错误 | 保留 `source`，用 `context()` |
| 生产环境 panic | 对外部输入 `unwrap` | 返回 `Result`，边界处理 |
| 错误信息对用户不可读 | 只输出 `Debug` 或裸错误码 | `Display` 面向用户，`Debug` 面向日志 |
| 错误类型爆炸 | 每层定义新包装但无信息增益 | 使用 `anyhow` 或统一错误枚举 |

## 参考

- [Rust Book: Error Handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html)
- [anyhow docs](https://docs.rs/anyhow)
- [thiserror docs](https://docs.rs/thiserror)
