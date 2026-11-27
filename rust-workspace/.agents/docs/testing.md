# 测试

Rust 内建三种测试：单元测试（`#[cfg(test)]` 模块）、集成测试（`tests/` 目录）、文档测试（doc comment 中的代码块）。进阶场景使用 rstest、mockall、proptest、criterion、insta、trybuild。

## 单元测试

```rust
// src/lib.rs
pub fn add(a: i32, b: i32) -> i32 { a + b }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_works() {
        assert_eq!(add(1, 2), 3);
    }

    #[test]
    #[should_panic(expected = "boom")]
    fn panic_case() {
        panic!("boom");
    }
}
```

`#[cfg(test)]` 让测试代码只在 `cargo test` 时编译；单元测试可访问私有项。断言宏：`assert!`、`assert_eq!`、`assert_ne!`、`matches!`；失败信息可自定义。

## 集成测试

```text
mycrate/
├── src/lib.rs
└── tests/
    ├── api.rs
    └── common/mod.rs
```

```rust
// tests/api.rs
use mycrate::add;

#[test]
fn public_api() {
    assert_eq!(add(2, 3), 5);
}
```

集成测试通过公开 API 使用 crate，验证外部调用体验。共享辅助代码放 `tests/common/mod.rs`。

## 文档测试

```rust
/// 将字符串转为大写。
///
/// # Examples
/// ```
/// use mycrate::shout;
/// assert_eq!(shout("hi"), "HI");
/// ```
pub fn shout(s: &str) -> String { s.to_uppercase() }
```

`cargo test --doc` 运行文档测试；示例代码必须可编译。需要忽略的示例用 `no_run` 或 `ignore` 标注。

## 常用命令

```powershell
cargo test                       # 所有测试（单元/集成/文档）
cargo test -p mycrate            # 指定 crate
cargo test -- --nocapture        # 显示 println 输出
cargo test test_name             # 按名称过滤
cargo test --release             # 发布模式测试
cargo nextest run                # 更快、隔离的测试运行器（cargo-nextest）
```

## 高级测试工具

```toml
[dev-dependencies]
rstest = "0.26"
mockall = "0.13"
proptest = "1"
criterion = "0.5"
insta = "1"
trybuild = "1"
```

- **rstest**：参数化测试与 fixture。
- **mockall**：为 trait/struct 生成 mock，验证调用期望。
- **proptest / quickcheck**：属性测试，自动生成输入验证不变量。
- **criterion**：统计严谨的 benchmark。
- **insta**：快照测试，适合配置/输出稳定性。
- **trybuild**：编译失败测试，验证错误信息（库开发）。
- **cargo-fuzz**：模糊测试，需要 nightly + libfuzzer-sys。

```rust
use rstest::rstest;

#[rstest]
#[case(1, 2, 3)]
#[case(2, 3, 5)]
fn add_cases(#[case] a: i32, #[case] b: i32, #[case] expected: i32) {
    assert_eq!(a + b, expected);
}
```

## 测试设计建议

1. 单元测试覆盖纯逻辑与边界条件；集成测试验证模块组合。
2. 外部依赖通过 trait 抽象，测试中用 mock 或 fake 替换。
3. 测试名表达行为与预期，如 `rejects_empty_email`。
4. 避免测试依赖执行顺序、网络、系统时间；注入时钟/随机源。
5. 异步测试用 `#[tokio::test]`，数据库测试用事务回滚或临时库。
6. 对公开 API 维护文档测试，作为使用示例。

## 常见坑

| 现象 | 原因 | 修复 |
|---|---|---|
| 测试间互相影响 | 共享全局状态/文件 | 隔离状态，使用临时目录 |
| `assert_eq!` 输出不可读 | 类型未实现 Debug | 派生 Debug 或用自定义消息 |
| 异步测试卡住 | 未使用异步测试宏 | `#[tokio::test]` |
| 文档测试失败但单元测试通过 | 示例代码未同步更新 | 更新文档示例 |
| benchmark 结果噪声大 | 环境不稳定 | 使用 criterion，固定环境 |

## 参考

- [Rust Book: Testing](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [cargo-nextest](https://nexte.st/)
- [criterion.rs](https://bheisler.github.io/criterion.rs/book/)
