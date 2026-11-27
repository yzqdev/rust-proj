---
name: rust-documentation
description: Rust 文档编写指南，用于 rustdoc、文档测试、crate 级文档与公开 API 示例维护。
---

# Rust 文档编写

## Overview

Rust 文档既是给人看的说明，也是可执行的测试。`rustdoc` 从源码注释生成文档，文档中的代码块可通过 `cargo test --doc` 验证。好的文档解释 API 的用途、前置条件、错误情况与示例。

## 适用场景

- 为 crate/模块/函数编写文档注释。
- 维护 README 与 API 文档的一致性。
- 通过文档测试保证示例可编译。

## 知识依据

- [代码示例规范](../../docs/code-examples-guidelines.md)、[官方资料索引](../../docs/references-official.md)
- [测试](../../docs/testing.md)、[API Guidelines](../../docs/references-official.md)
- [工具链](../../docs/toolchain.md)、[Cargo 与 Workspace](../../docs/cargo-workspace.md)

## 文档层次

1. **Crate 级文档**：`//!` 写在 `lib.rs` 顶部，说明 crate 目标、主要功能与快速示例。
2. **模块文档**：`//!` 说明模块职责与边界。
3. **项文档**：`///` 说明函数/类型/trait 的用途、参数、返回值、错误与安全要求。
4. **README**：面向新用户，包含安装、示例、最小可运行代码。
5. **CHANGELOG**：记录版本变化与破坏性变更。

## 写法要点

- 第一句话概括“这个 API 做什么”，后续补充使用场景。
- `# Examples` 提供可运行示例；`# Errors` 说明何时返回 Err。
- `# Safety` 说明 unsafe 函数的不变量。
- `# Panics` 说明可能的 panic 条件。
- 用 [`Type`] 或 [`function()`] 链接相关项，减少重复说明。
- 示例代码依赖真实可编译；必要时用 `no_run` 或 `ignore` 标注。

```rust
/// 解析端口字符串。
///
/// # Errors
/// 当输入不是有效 u16 时返回 [`std::num::ParseIntError`]。
///
/// # Examples
/// ```
/// let port = parse_port("8080").unwrap();
/// assert_eq!(port, 8080);
/// ```
pub fn parse_port(s: &str) -> Result<u16, std::num::ParseIntError> {
    s.parse()
}
```

## 工作方式

1. 先确定读者：库使用者、贡献者还是运维人员。
2. 为公开 API 编写 rustdoc，覆盖用途、错误、示例与相关项。
3. 用 `cargo doc --no-deps --open` 检查渲染效果。
4. 用 `cargo test --doc` 验证示例代码。
5. 同步 README 与 CHANGELOG，避免文档与代码漂移。

## 常见坑

| 现象 | 原因 | 处理 |
|---|---|---|
| 文档示例无法编译 | 缺依赖或旧 API | 更新示例并运行 doc test |
| 公开项缺少说明 | 只写代码不写文档 | 为 public API 补 rustdoc |
| unsafe API 无安全说明 | 调用者不知道不变量 | 添加 `# Safety` |
| 文档与 README 重复且不一致 | 多处维护同一内容 | README 指向文档，保留一个权威来源 |
| 内部链接失效 | 重命名未同步 | `cargo doc` 检查警告 |

## 输出

列出新增/修改的文档位置、示例验证结果（`cargo test --doc`）、未验证项与原因。
