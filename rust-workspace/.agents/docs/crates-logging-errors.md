# 日志与错误处理 crate

## 概念与用途

- 错误库：`anyhow`（应用边界，动态错误 + context）、`thiserror`（库作者，派生 `Error`）、`eyre`（可替换的 `anyhow`）、`color-eyre`（人类友好回溯）。
- 日志库：`log` 是门面（facade），`env_logger` 是简单实现；`tracing` 支持 span/事件与异步上下文，`tracing-subscriber` 负责格式化与过滤。
- 应用建议：库用 `thiserror` 定义枚举错误；二进制用 `anyhow::Result` 做 main 返回；服务用 `tracing` 记录结构化字段。

## 核心 API/配置

- `thiserror::Error` + `#[error("...")]`、`#[from]`、`#[source]`；不要在同一个错误枚举里混用 `#[from]` 导致 `From` 冲突。
- `anyhow::{Context, bail, anyhow}`；`.context("...")` 添加只读上下文，`.with_context(|| ...)` 延迟格式化。
- `tracing::{trace, debug, info, warn, error, instrument, span, info_span}`；`#[instrument]` 记录函数参数与耗时（注意敏感字段用 `skip`）。
- `tracing_subscriber::fmt()` + `EnvFilter`；过滤器示例 `RUST_LOG=myapp=debug,tower_http=info,warn`。
- `log::info!` 与 `tracing::info!` 宏语法类似但后端不同；`tracing-log` 可桥接 `log` 事件（待核实当前版本配置）。

## Cargo.toml 依赖片段

```toml
[dependencies]
anyhow = "1"
thiserror = "2"       # 以 docs.rs 当前版为准
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "fmt"] }
log = "0.4"
env_logger = "0.11"
# eyre = "0.6"
# color-eyre = "0.6"
```

## 可运行示例（含中文注释）

```rust
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;
use thiserror::Error;
use tracing::{error, info, instrument};
use tracing_subscriber::EnvFilter;

// 库内部：强类型错误，供调用方 match
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("配置文件 {path} 读取失败")]
    Read {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("配置字段缺失: {0}")]
    Missing(String),
}

#[instrument(skip(content), fields(len = content.len()))] // 跳过敏感内容，仅记录长度
pub fn parse(content: &str) -> Result<u32, ConfigError> {
    content.trim().parse().map_err(|_| ConfigError::Missing("timeout".into()))
}

fn load(path: &Path) -> Result<u32> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("读取 {:?} 失败", path))?; // anyhow 添加上下文
    parse(&content).with_context(|| "解析配置失败").map_err(Into::into)
}

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| EnvFilter::new("info"))) // 默认 info
        .init();

    let path = Path::new("config.txt");
    match load(path) {
        Ok(v) => info!("timeout = {v}"),
        Err(e) => {
            error!("加载配置失败: {e:#}"); // {:#} 展开 anyhow 上下文链
            return Err(e);
        }
    }
    Ok(())
}
```

## 常见坑与修复

- `thiserror` 错误类型实现 `std::error::Error`，`anyhow` 的 `?` 需要 `Send + Sync + 'static`；含 `Rc<...>` 的错误无法直接转 `anyhow::Error`。
- `RUST_LOG=debug` 在 Windows PowerShell 中用 `pwsh` 设置：`$env:RUST_LOG="myapp=debug"; cargo run`。
- `tracing_subscriber::fmt().init()` 只能调用一次；测试中用 `try_init()` 或 `subscriber::with_default` 作用域避免全局冲突。
- `#[instrument]` 默认记录所有参数（Debug 格式），密码/token 参数用 `skip` 或 `skip_all` + `fields(...)` 显式声明。
- `log` 门面若没有初始化任何 logger，宏静默丢弃；服务启动早期先初始化日志。
- `error!("{}", err)` 只显示顶层消息；`anyhow` 用 `{:#}` 显示全部上下文链，回溯需启用 `backtrace` feature 或 `color-eyre`。

## 与其他方案对比

| 维度 | anyhow | thiserror | eyre / color-eyre |
|---|---|---|---|
| 定位 | 应用层简化传播 | 库定义结构化错误 | 可定制报告 + 友好回溯 |
| 是否可 match | 否（动态） | 是 | 否（动态） |
| 上下文 | `.context()` | 靠枚举字段 | `.wrap_err()` |

- `log`/`env_logger`：轻量、同步、生态广；`tracing`/`tracing-subscriber`：结构化字段、span、异步任务关联，适合服务。
- 参考 [Cargo 工作区](cargo-workspace.md) 组织库/二进制 crate 的错误边界，参考 [测试](testing.md) 处理日志初始化。

## 官方文档

- https://docs.rs/anyhow / https://docs.rs/thiserror / https://docs.rs/eyre / https://docs.rs/color-eyre
- https://docs.rs/tracing / https://docs.rs/tracing-subscriber / https://docs.rs/log / https://docs.rs/env_logger
- 相关：[错误处理](error-handling.md)、[异步基础](async-fundamentals.md)、[Tokio](tokio.md)
