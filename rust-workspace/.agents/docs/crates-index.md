# 常用 Crate 索引

本索引把 Rust 生态按 Domain 分组，链接到专题文档。具体版本、API 与维护状态请以 [docs.rs](https://docs.rs/) 和项目官方仓库为准；本工作区不写死版本号。

| 领域 | 覆盖内容 | 文档 |
|---|---|---|
| 序列化与数据 | serde、serde_json、serde_yaml、toml、bincode、postcard、csv、rmp-serde、ron | [序列化 Crate](crates-serialization.md) |
| 错误与日志 | anyhow、thiserror、eyre、color-eyre、tracing、tracing-subscriber、log、env_logger | [错误与日志 Crate](crates-logging-errors.md) |
| 命令行 | clap、argh、dialoguer、inquire、indicatif、console、colored、owo-colors、comfy-table、ratatui | [CLI Crate](crates-cli.md) |
| 工具类 | itertools、rayon、crossbeam、parking_lot、dashmap、once_cell、lazy_static、bytes、smallvec、indexmap、ahash、regex、glob、walkdir、ignore、notify、uuid、ulid、chrono、time、rand | [工具类 Crate](crates-utilities.md) |
| 网络与 HTTP | reqwest、ureq、hyper、tower、tower-http、axum、tokio-tungstenite、tungstenite、socket2、hickory-resolver | [网络 Crate](crates-network.md) |
| 数据库 | sqlx、diesel、sea-orm、sea-query、rusqlite、mongodb、redis、deadpool、bb8 | [数据库 Crate](crates-database.md) |
| 配置 | config、figment、dotenvy、envy、toml、serde | [配置 Crate](crates-config.md) |
| Web 框架 | Axum、Actix Web、Rocket、Poem、Warp | [Web 框架](web-frameworks.md)、[Web Crate](web-crates.md) |
| 系统编程 | libc、nix、sysinfo、windows、windows-sys、notify、which、dirs、memmap2、interprocess | [系统编程](systems-programming.md)、[Windows 开发](windows-development.md) |
| FFI | bindgen、cbindgen、cc、cmake、cxx、autocxx、pyo3、maturin、napi-rs、jni、uniffi | [FFI](ffi.md)、[跨语言互操作](ffi-interop.md) |
| WASM / 桌面 / 图形 | wasm-bindgen、wasm-pack、Trunk、Leptos、Yew、Dioxus、Tauri、egui、iced、Slint、Bevy、wgpu | [WASM](wasm.md)、[桌面](desktop.md)、[图形游戏](graphics-games.md)、[多媒体](multimedia.md) |
| 性能与质量 | criterion、cargo flamegraph、samply、dhat、tracy、cargo-nextest、cargo-audit | [性能分析](performance-profiling.md)、[代码质量](code-quality.md)、[开发工具](dev-tools.md) |

## 选型方法

1. 明确需求：同步/异步、平台、no_std、许可证、MSRV。
2. 查 docs.rs 的版本、文档完整度、最近更新时间、features。
3. 检查是否与现有依赖功能重复。
4. 小规模试用，验证 API 与性能。
5. 锁定版本并记录选择理由。

## 参考

- [crates.io](https://crates.io/)
- [docs.rs](https://docs.rs/)
- [Lib.rs](https://lib.rs/)
