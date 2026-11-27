# 代码示例规范

本文件规定本知识库中 Rust 代码示例的写法与验证标准，确保示例可运行、可追溯、可维护。

## 示例要求

1. 使用真实、可编译的 Rust 代码，避免伪代码充数。
2. 标注文件名与所属模块，例如 `src/domain/user.rs`。
3. 复杂示例提供完整上下文：依赖、导入、类型定义、入口函数、运行结果。
4. 给出 `Cargo.toml` 依赖片段，避免“忘记加依赖”。
5. 对关键 API 用中文注释解释“为什么这样写”。
6. 解释运行结果与关键语法背后的原理。
7. 展示常见错误及修复方式。
8. 重要知识点提供从基础到进阶的多个示例。
9. 涉及 Edition/版本差异时明确标注。
10. Nightly API 必须单独标注并给出稳定替代建议。

## 示例模板

```toml
# Cargo.toml
[dependencies]
serde = { version = "1", features = ["derive"] }
```

```rust
// src/main.rs
use serde::Serialize;

#[derive(Serialize)]
struct User { name: String }

fn main() {
    let u = User { name: "Ada".into() };
    println!("{}", serde_json::to_string(&u).unwrap());
}
```

运行结果：

```text
{"name":"Ada"}
```

说明：`derive(Serialize)` 在编译期生成序列化实现；`unwrap()` 仅用于示例，生产代码应返回 `Result`。

## 验证策略

- 纯标准库示例：放进临时 crate，用 `cargo check` / `cargo test` 验证。
- 第三方库示例：核对 `docs.rs` 对应版本 API，必要时用小工程验证。
- 平台相关示例：标注目标平台；Windows 示例在 `x86_64-pc-windows-msvc` 下验证。
- 异步示例：明确 Runtime，用 `#[tokio::test]` 或 `#[tokio::main]`。
- 无法验证的示例：标注“未验证 + 原因”，不声称通过。

## 临时验证目录

验证用临时 crate 放在 `.ai-workspace/temp/`，该目录被 `.gitignore` 忽略。一次性验证代码任务结束后清理；有复用价值的脚本放 `.ai-workspace/scripts/`。详见 [artifact_guide.md](artifact_guide.md)。

## 常见错误写法

| 反例 | 问题 | 正确做法 |
|---|---|---|
| 省略 import 与依赖 | 读者无法运行 | 给出完整上下文 |
| `// ...` 跳过关键逻辑 | 无法理解数据流 | 提供最小可运行代码 |
| 生产代码示例中滥用 unwrap | 传播错误习惯 | 示例中说明用途，生产用 Result |
| 使用过时 API | 误导 | 核对 docs.rs 当前版本 |
| Nightly 特性不标注 | 稳定版无法编译 | 标注并给替代 |

## 参考

- [Rustdoc 文档测试](https://doc.rust-lang.org/rustdoc/documentation-tests.html)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
