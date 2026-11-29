# Tauri 后端常用 Rust 库

本文件整理 Tauri 桌面应用后端常用 crate，重点说明"在 Tauri 中怎么用"和"什么时候不需要引入"。通用 crate 用法先查 Rust 工作区：`F:\rust-proj\rust-workspace\.agents\docs\crates-index.md`。

## 一、基础组合

| 类别 | crate | 在 Tauri 中的用途 | 注意事项 |
|---|---|---|---|
| 异步运行时 | `tokio` | 异步命令、后台任务、数据库、网络 | Tauri 自带 `tauri::async_runtime`，复杂场景可直接用 Tokio；不要在同一项目混用不兼容运行时 |
| 序列化 | `serde`、`serde_json` | 命令参数/返回值、事件 payload、配置 | 命令返回值必须可序列化；大对象注意 IPC 开销 |
| 错误处理 | `thiserror`、`anyhow` | 业务错误类型、内部上下文 | 命令错误要能序列化给前端；`anyhow::Error` 不能直接作为命令错误类型 |
| 日志 | `tracing`、`tracing-subscriber` | 结构化日志、性能诊断 | 也可用 `tauri-plugin-log` 统一 Rust/前端/文件日志 |
| 时间 | `chrono`、`time` | 时间戳、日期格式化 | 与 `serde` 配合时启用对应 feature |
| UUID | `uuid` | 实体 ID、请求 ID | 启用 `v4`、`serde` feature |

## 二、网络与 HTTP

| crate | 用途 | 说明 |
|---|---|---|
| `reqwest` | 后端 HTTP 客户端 | 启用 `json`、`rustls-tls` 或 `native-tls`；在异步命令中直接 `await` |
| `url` | URL 解析与规范化 | 处理用户输入链接、白名单校验 |
| `tokio-tungstenite` | WebSocket 客户端 | 需要长连接时使用；简单场景可用官方 websocket 插件 |

选择建议：

- 前端 `fetch` 能满足、且目标服务允许 CORS → 不必走后端。
- 需要隐藏 API Key、绕过 CORS、访问本地网络或做流式处理 → 用 Rust 后端 `reqwest`。
- 不要为了"统一"把所有 HTTP 请求都搬到后端，IPC 也有序列化成本。

## 三、数据库

| crate | 用途 | 说明 |
|---|---|---|
| `sqlx` | 异步 SQL、连接池、迁移 | 推荐 SQLite/PostgreSQL/MySQL；SQLite 启用 `runtime-tokio`、`sqlite`、`migrate` |
| `rusqlite` | 同步 SQLite 绑定 | 轻量、API 直接；配合 `bundled` feature 可自带 SQLite；在异步命令中用 `spawn_blocking` |
| `sea-orm` | ORM（基于 SQLx） | 模型复杂、需要关系映射时考虑；不是 Tauri 官方方案 |
| `diesel` | 同步 ORM | 可用，但与异步命令结合需要额外处理 |

Tauri 场景建议：

- 中小型应用：`sqlx` + `SqlitePool` + `sqlx::migrate!`，业务逻辑封装在 repository 层。
- 极简工具：`rusqlite` + 单个连接 + `Mutex`，减少异步复杂度。
- 前端直接 CRUD 原型：官方 `sql` 插件；正式业务不建议把 SQL 暴露给前端。

## 四、日志与诊断

| crate | 用途 | 说明 |
|---|---|---|
| `tracing` | 结构化日志、span | 与 `tracing-subscriber` 搭配；异步任务中保留 span 便于排查 |
| `tracing-subscriber` | 日志初始化、过滤 | `EnvFilter` 读取 `RUST_LOG` |
| `tauri-plugin-log` | 统一日志插件 | 支持前端日志、文件轮转；适合需要用户侧日志的应用 |

## 五、文件与系统

| crate | 用途 | 说明 |
|---|---|---|
| `notify` | 文件系统监听 | 监听项目目录、配置文件变化；注意去抖与跨平台差异 |
| `walkdir` | 递归遍历目录 | 扫描、批量导入 |
| `globset` | 路径匹配 | 实现忽略规则 |
| `sysinfo` | 系统/进程信息 | CPU、内存、进程列表 |
| `arboard` | 剪贴板 | 后端读写剪贴板；简单场景用官方 clipboard 插件 |
| `open` | 用默认程序打开文件/URL | Tauri 项目优先用 `tauri-plugin-opener` |
| `winreg` | Windows 注册表 | 仅 Windows，用 `#[cfg(target_os = "windows")]` 隔离 |
| `windows` | Windows API 绑定 | 需要 COM、Win32、通知等能力时使用；按需启用 feature |
| `keyring` | 系统凭据库 | 保存令牌/密码，比明文配置安全 |

## 六、并发与数据结构

| crate | 用途 | 说明 |
|---|---|---|
| `parking_lot` | 更快的同步锁 | 可作为 `std::sync::Mutex` 替代；不要在 `.await` 前持有锁 |
| `dashmap` | 并发 HashMap | 多任务共享缓存；注意一致性 |
| `indexmap` | 保序 HashMap | 需要稳定输出顺序时使用 |
| `crossbeam-channel` | 多生产者多消费者通道 | 后台线程与异步任务通信 |
| `tokio::sync::{mpsc, Mutex, RwLock}` | 异步通道与锁 | 异步命令中优先使用；避免阻塞运行时 |

## 七、配置、压缩与其它

| crate | 用途 | 说明 |
|---|---|---|
| `toml` / `serde_yaml`（生态） | 配置文件解析 | TOML 适合用户配置；YAML 生态维护状态需自行确认 |
| `config` | 多层配置合并 | 环境变量、文件、默认值 |
| `regex` | 正则 | 输入校验、文本处理 |
| `zip`、`flate2` | 压缩/解压 | 导入导出、备份 |
| `csv` | CSV 读写 | 数据导入导出 |
| `image` | 图片处理 | 缩略图、格式转换 |
| `clap` | 命令行参数 | 同一二进制需要 CLI 模式时使用；GUI 应用通常不需要 |

## 八、选择原则

1. **先看 Tauri 是否已提供**：路径、窗口、剪贴板、通知、对话框等优先用 Tauri API 或官方插件。
2. **再看 Rust 工作区是否已有结论**：通用 crate 的选型、feature、版本兼容性先查 Rust 工作区。
3. **按需引入**：不要为了"以后可能用到"添加依赖；每个依赖都会增加编译时间与二进制体积。
4. **注意 feature 与运行时**：`sqlx`、`reqwest`、`tokio` 的 feature 组合会显著影响编译；在 `src-tauri/Cargo.toml` 中显式声明。
5. **Windows 专属依赖要隔离**：在 `Cargo.toml` 使用 `[target.'cfg(windows)'.dependencies]`，代码用 `cfg` 条件编译。
6. **版本跟随 Tauri 生态**：与 Tauri 强相关的 crate（`tauri-*`）使用 2.x；普通 crate 用当前稳定版本，升级前看变更日志。
