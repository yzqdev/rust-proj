# 官方资料与权威参考索引

Rust 生态更新频繁，知识库以官方文档和项目官方仓库为权威来源。第三方库优先查 `docs.rs` 与官方仓库，不依赖过时博客教程。

## Rust 官方核心资料

| 资料 | 地址 | 用途 |
|---|---|---|
| Rust 官网 | https://www.rust-lang.org/ | 安装、新闻、社区入口 |
| The Rust Programming Language（Book） | https://doc.rust-lang.org/book/ | 语言系统学习 |
| Rust Reference | https://doc.rust-lang.org/reference/ | 语言规范细节 |
| Rust Standard Library | https://doc.rust-lang.org/std/ | 标准库 API |
| Rust by Example | https://doc.rust-lang.org/rust-by-example/ | 示例驱动学习 |
| Rustonomicon | https://doc.rust-lang.org/nomicon/ | Unsafe 与底层机制 |
| The Cargo Book | https://doc.rust-lang.org/cargo/ | Cargo 与包管理 |
| Rust Edition Guide | https://doc.rust-lang.org/edition-guide/ | Edition 迁移 |
| Rust Compiler Development Guide | https://rustc-dev-guide.rust-lang.org/ | 编译器开发 |
| Rust API Guidelines | https://rust-lang.github.io/api-guidelines/ | 库 API 设计 |
| Rust Unstable Book | https://doc.rust-lang.org/unstable-book/ | Nightly 特性 |
| Rust Async Book | https://rust-lang.github.io/async-book/ | 异步模型 |

## 生态入口

| 资源 | 地址 | 用途 |
|---|---|---|
| crates.io | https://crates.io/ | 包仓库 |
| docs.rs | https://docs.rs/ | 库 API 文档 |
| Rust RFC | https://github.com/rust-lang/rfcs | 语言/生态设计提案 |
| rust-analyzer | https://rust-analyzer.github.io/ | IDE 语言服务 |
| Tokio | https://tokio.rs/ | 异步 Runtime |
| Axum | https://github.com/tokio-rs/axum | Web 框架 |
| serde | https://serde.rs/ | 序列化框架 |
| tracing | https://docs.rs/tracing | 结构化日志 |

## 使用原则

1. API 签名不确定时，先查 `docs.rs` 对应版本的文档。
2. 版本与维护状态不确定时，查 crates.io 页面、仓库 issue 与最近提交。
3. Nightly 特性查 Unstable Book，并在文档中标注。
4. 第三方框架示例优先使用官方仓库的 `examples/` 目录。
5. 不应把博客文章作为唯一依据；博客可作补充阅读。

## 参考链接维护

- 新增权威资料时按主题归类到上表。
- 链接失效时优先替换为官方文档新地址，并记录到 [工作日志](../memory/worklog.md)。
- 本文件只做索引，不复制官方文档正文。
