# 配置管理（config / figment / dotenvy / envy / toml / serde）

## 概念与用途

- `config`：多来源（文件、环境变量）分层合并，支持 YAML/TOML/JSON 等；适合传统应用配置。
- `figment`：显式 profile 与 provider 合并，API 更可组合；适合需要明确环境覆盖顺序的服务。
- `dotenvy`：从 `.env` 读取环境变量（开发期），不负责类型解析。
- `envy`：把环境变量反序列化为 serde 结构，简单直接。
- `toml` + `serde`：手写加载逻辑，最可控，适合库或小工具；见 [序列化](crates-serialization.md)。

## 核心 API/配置

- `config::Config::builder().add_source(config::File::with_name("config").required(false)).add_source(config::Environment::with_prefix("APP").separator("__")).build()?.try_deserialize()`。
- `figment::Figment::from(Toml::file("config.toml")).merge(Env::prefixed("APP_").split("__")).select(Profile::from_env_or("default", "dev"))`（API 细节以 docs.rs 为准）。
- `dotenvy::dotenv().ok();` 在 main 开头调用；不要在生产误加载 `.env`。
- `envy::prefixed("APP_").from_env::<Config>()`；嵌套字段用双下划线，若需自定义解析需手写。
- 敏感信息：不要写入仓库；用环境变量或密钥管理；日志中不要输出完整配置，派生 `Debug` 时把密码字段标记为 `#[serde(skip)]` 或自定义 Debug。

## Cargo.toml 依赖片段

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
toml = "0.9"
config = { version = "0.15", default-features = false, features = ["toml", "yaml", "env"] }
figment = { version = "0.10", features = ["toml", "env"] }
dotenvy = "0.15"
envy = "0.4"
```

## 可运行示例（中文注释）

```rust
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct AppConfig {
    #[serde(default = "default_port")]
    port: u16,
    #[serde(default)]
    database_url: String,
    #[serde(default)]
    log_level: String,
}

fn default_port() -> u16 { 8080 }

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 开发期可选加载 .env；生产由部署环境注入
    dotenvy::dotenv().ok();

    let cfg: AppConfig = config::Config::builder()
        .add_source(config::File::with_name("config").required(false)) // config.toml 可选
        .add_source(config::Environment::with_prefix("APP"))           // APP_PORT 等覆盖
        .build()?
        .try_deserialize()?;

    println!("port = {}, level = {}", cfg.port, cfg.log_level);
    // 敏感字段只判断存在，不打印内容
    assert!(!cfg.database_url.is_empty());
    Ok(())
}
```

## 常见坑与修复

- `config` 的 `Environment` 默认把字段名小写；`APP_PORT` 映射 `port`，嵌套用分隔符 `__` 需设置 `separator("__")`。
- `config::File::with_name("config")` 不写扩展名时会尝试多个格式，需启用对应 feature，否则运行时报“format not supported”。
- `envy` 对 `Option<T>` 与嵌套结构支持有限；缺失字段直接报错，复杂结构用 `config`/`figment`。
- `.env` 中带 `#` 的值需加引号；`dotenvy` 不会覆盖已存在的环境变量（符合预期）。
- `toml` 顶层不能是数组；把列表放在字段里。
- 敏感信息不要进 `Debug` 输出：配置结构里的密码字段可包装成自定义类型，手动实现 `Debug` 掩码。
- 环境变量值是字符串，数字解析失败会变成配置加载错误；在边界处给出明确错误信息。

## 与其他方案对比

| 方案 | 合并/优先级 | 适合 |
|---|---|---|
| `config` | 多 source 覆盖 | 传统应用、多格式 |
| `figment` | profile + provider | 明确 dev/prod 分层 |
| `envy` | 仅环境变量 | 容器化小服务 |
| `toml` + serde | 手动 | 库、强可控场景 |

- `dotenvy` 只解决“开发期把变量放进进程”，与类型解析库组合使用。
- 配置结构复用见 [Cargo 工作区](cargo-workspace.md)；服务配置与启动见 [Web 工程](web-engineering.md)。

## 官方文档

- https://docs.rs/config / https://docs.rs/figment / https://docs.rs/dotenvy / https://docs.rs/envy
- https://docs.rs/toml / https://serde.rs/
- 相关：[序列化与数据格式](crates-serialization.md)、[CLI](crates-cli.md)、[系统编程](systems-programming.md)（环境变量 API）
