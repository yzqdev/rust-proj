# Crate 速查

按场景列出常用 crate 与选型提示。版本与 API 以 [docs.rs](https://docs.rs/) 和项目官方文档为准；本表不固定具体版本，避免过时。

## 序列化

| Crate | 用途 | 选型提示 |
|---|---|---|
| serde | 序列化框架 | 事实标准，配 derive |
| serde_json | JSON | Web API 常用 |
| serde_yaml | YAML | 配置文件；注意维护状态 |
| toml | TOML | Cargo/应用配置 |
| bincode | 紧凑二进制 | Rust 内部 RPC，跨语言需谨慎 |
| postcard | 嵌入式友好二进制 | no_std、低开销 |
| csv | CSV | 表格数据 |
| rmp-serde | MessagePack | 跨语言二进制 |
| ron | Rusty Object Notation | 配置/数据，保留类型名 |

## 错误与日志

| Crate | 用途 |
|---|---|
| anyhow | 应用错误聚合与上下文 |
| thiserror | 库错误类型派生 |
| eyre / color-eyre | 彩色错误链与报告 |
| tracing / tracing-subscriber | 结构化日志与 span |
| log / env_logger | 简单日志门面与实现 |

## CLI

| Crate | 用途 |
|---|---|
| clap | 参数解析（derive 模式推荐） |
| argh | 轻量参数解析 |
| dialoguer / inquire | 交互式提示 |
| indicatif | 进度条 |
| console / colored / owo-colors | 终端着色 |
| comfy-table | 表格输出 |
| ratatui | 终端 UI |

## 异步与网络

| Crate | 用途 |
|---|---|
| tokio | 主流异步 Runtime |
| reqwest | HTTP 客户端 |
| ureq | 同步 HTTP 客户端 |
| hyper | 底层 HTTP 实现 |
| tower / tower-http | 中间件生态 |
| axum | Web 框架（Tokio 团队） |
| tokio-tungstenite / tungstenite | WebSocket |
| socket2 | 底层 socket 配置 |
| hickory-resolver | DNS 解析 |

## 数据库

| Crate | 用途 |
|---|---|
| sqlx | 异步 SQL，编译期检查（特性） |
| diesel | 同步 ORM，成熟 |
| sea-orm | 异步 ORM，基于 sea-query |
| sea-query | 类型安全查询构造 |
| rusqlite | SQLite 绑定 |
| mongodb | MongoDB 驱动 |
| redis | Redis 客户端 |
| deadpool / bb8 | 连接池 |

## 工具与并发

| Crate | 用途 |
|---|---|
| itertools | 迭代器扩展 |
| rayon | 数据并行 |
| crossbeam | 通道、作用域线程、epoch |
| parking_lot | 高性能锁 |
| dashmap | 并发 HashMap |
| once_cell / lazy_static | 懒初始化（优先 once_cell） |
| bytes | 零拷贝字节缓冲 |
| smallvec | 小数组优化 |
| indexmap | 保序 HashMap |
| ahash | 高性能哈希 |
| regex | 正则 |
| glob / walkdir / ignore | 路径匹配与遍历 |
| notify | 文件监控 |
| uuid / ulid | 唯一 ID |
| chrono / time | 时间日期 |
| rand | 随机数 |

## 配置

| Crate | 用途 |
|---|---|
| config | 多源配置合并 |
| figment | 分层配置 |
| dotenvy | .env 文件 |
| envy | 环境变量反序列化 |
| toml / serde | 配置文件解析 |

## Web 工程

| Crate | 用途 |
|---|---|
| utoipa / aide | OpenAPI 文档生成 |
| validator | 请求校验 |
| jsonwebtoken | JWT |
| argon2 / bcrypt | 密码哈希 |
| lettre | 邮件发送 |
| rustls | TLS |

## 系统 / Windows / FFI

| Crate | 用途 |
|---|---|
| libc / nix | POSIX 系统 API |
| sysinfo | 系统信息 |
| windows / windows-sys | Windows API 绑定 |
| notify | 文件监控 |
| which | 查找可执行文件 |
| dirs / directories | 标准目录 |
| fs_extra | 增强文件操作 |
| memmap2 | 内存映射 |
| daemonize / interprocess | 守护进程/IPC |
| bindgen / cbindgen | C 绑定生成 |
| cc / cmake | 构建 C/C++ |
| cxx / autocxx | C++ 互操作 |
| pyo3 / maturin | Python 扩展 |
| napi-rs | Node.js 插件 |
| jni | Java 互操作 |
| uniffi | 多语言绑定生成 |

## WASM / 桌面 / 图形

| Crate | 用途 |
|---|---|
| wasm-bindgen / wasm-pack | Rust↔JS 绑定 |
| js-sys / web-sys | JS/Web API 绑定 |
| trunk | WASM 前端构建 |
| leptos / yew / dioxus | Rust 前端框架 |
| tauri | 桌面应用 |
| egui / eframe / iced / slint | GUI 框架 |
| winit / wgpu | 窗口与 GPU 渲染 |
| bevy / fyrox / macroquad | 游戏引擎 |
| image / rodio / cpal | 图像与音频 |

## 详细文档索引

- [序列化](crates-serialization.md)、[错误与日志](crates-logging-errors.md)、[CLI](crates-cli.md)
- [工具库](crates-utilities.md)、[网络](crates-network.md)、[数据库](crates-database.md)、[配置](crates-config.md)
- [Web 框架](web-frameworks.md)、[Web Crate](web-crates.md)
- [开发工具](dev-tools.md)
