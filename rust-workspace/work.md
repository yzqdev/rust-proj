# Rust 完整技术知识库与 AI 开发工作区生成任务

我希望使用 `gen-skill` Skill，在当前工作区生成一套完整、系统、尽可能详尽的 **Rust AI 开发工作区（Rust AI Development Workspace）**。

这套工作区将专门用于 Rust 项目的学习、开发、调试、维护、重构、性能优化以及跨平台开发。

不要仅仅生成一份 Rust 基础语法教程，而是要建立一套具有实际开发价值的 Rust 技术知识库，覆盖 Rust 语言本身、标准库、Cargo 生态、常用第三方 Crate、异步编程、Web 开发、系统编程、FFI、WASM、测试、调试、性能分析、工程化实践等内容。

要求尽可能详细，知识覆盖面广，文档结构清晰，示例代码具有实际参考价值。

---

# 一、总体目标

使用 `gen-skill` Skill 完成工作区的生成，不要绕过该 Skill 自行模拟其生成流程。

在正式生成之前：

1. 首先阅读并理解 `gen-skill` Skill 的完整使用说明。
2. 了解 Skill 支持的工作区生成方式、文档组织方式、Skill 生成方式及相关约束。
3. 检查当前工作区已有的文件、目录、配置和 AI 开发规范。
4. 尽量复用现有的知识库、工具和工作区基础设施，避免重复创建相同内容。
5. 根据 Rust 技术体系设计完整的知识库内容。
6. 通过 `gen-skill` Skill 生成对应的技术文档、开发规范、Skills 和辅助资料。

不要随意覆盖已有文件，不要破坏当前工作区原有配置。

工作区目录结构应根据 `gen-skill` Skill 的设计和当前工作区规范决定，不要为了满足本提示词而强制创建一套与现有体系冲突的目录结构。

最终目标是让 AI Agent 能够依靠这套工作区，独立完成从 Rust 项目初始化到复杂项目开发、调试、测试和维护的工作。

# 二、Rust 语言基础

建立完整的 Rust 基础语法知识库，不能只介绍简单语法，需要覆盖实际开发中涉及的语言特性。

## 2.1 Rust 语言概述

- Rust 的设计目标与核心特性
- Rust 与 C、C++、Go、Java 的区别
- Rust 的内存安全机制
- 零成本抽象
- 编译型语言特性
- Rust 的所有权模型
- Rust 的应用场景
- Rust 生态系统介绍
- Rust 程序的编译与执行流程
- Rust 编译器与 LLVM 的关系

## 2.2 基础语法

- 变量与可变性
- 常量与静态变量
- 基础数据类型
- 整数、浮点数、布尔值、字符
- 字符串与字符串切片
- 数组与元组
- 结构体
- 枚举
- 模式匹配
- if、loop、while、for
- 函数与方法
- 闭包
- 泛型
- Trait
- Trait Bound
- 生命周期
- 模块系统
- 路径与可见性
- use 与 pub
- 常量泛型
- 类型别名
- 类型推导
- 类型转换
- 运算符重载
- Deref 与 Drop
- 属性宏与条件编译
- 宏系统

每个语法主题都应提供：

1. 基本概念。
2. 语法说明。
3. 完整代码示例。
4. 常见使用场景。
5. 容易出现的错误。
6. 与其他语言的区别。
7. 推荐的开发实践。

## 2.3 所有权与内存管理

这是 Rust 最重要的知识体系之一，需要重点建设。

- Ownership 所有权
- Borrowing 借用
- References 引用
- Mutable References 可变引用
- Move 语义
- Copy 与 Clone
- 生命周期 Lifetime
- 生命周期省略规则
- 生命周期标注
- 静态生命周期
- 结构体生命周期
- 函数生命周期
- 泛型生命周期约束
- NLL 非词法生命周期
- 借用检查器
- 内存布局
- 栈与堆
- 智能指针
- 内存泄漏
- 循环引用
- 内部可变性

重点介绍以下类型：

- Box<T>
- Rc<T>
- Arc<T>
- Cell<T>
- RefCell<T>
- Mutex<T>
- RwLock<T>
- Weak<T>
- Pin<T>
- Cow<T>

解释每种类型的使用场景、线程安全属性、性能特点和使用限制。

## 2.4 错误处理

- Option<T>
- Result<T, E>
- Some 与 None
- Ok 与 Err
- ? 运算符
- panic!
- unwrap 与 expect
- 自定义错误类型
- 错误传播
- 错误转换
- anyhow
- thiserror
- 错误上下文
- 错误处理最佳实践

## 2.5 高级语言特性

- 高阶函数
- 闭包捕获
- Iterator 迭代器
- IntoIterator
- From 与 Into
- TryFrom 与 TryInto
- AsRef 与 AsMut
- Borrow 与 ToOwned
- Deref 与 DerefMut
- Drop
- Send 与 Sync
- Sized 与 ?Sized
- dyn Trait
- impl Trait
- Trait 对象
- 关联类型
- GAT
- HRTB
- PhantomData
- 内部可变性
- Unsafe Rust
- 原始指针
- Unsafe Trait
- FFI 安全边界
- 宏规则 macro_rules!
- 声明宏
- 过程宏
- 派生宏
- 属性宏
- 函数式宏

# 三、Rust 工具链与常用命令

建立独立的 Rust 工具链文档，要求命令解释清晰，提供 Windows PowerShell 7 环境下的使用示例，同时兼顾 Linux 和 macOS。

## 3.1 Rust 安装与版本管理

重点介绍：

- rustup
- rustc
- cargo
- Rust 官方安装方式
- stable / beta / nightly
- Rust 工具链切换
- Rust 目标平台管理
- Rust 组件管理
- Rust 更新与卸载
- rust-toolchain.toml
- rustup override
- rustup target
- rustup component

## 3.2 Cargo 常用命令

完整介绍：

- cargo new
- cargo init
- cargo build
- cargo check
- cargo run
- cargo test
- cargo bench
- cargo clean
- cargo update
- cargo add
- cargo remove
- cargo tree
- cargo metadata
- cargo doc
- cargo fmt
- cargo clippy
- cargo fix
- cargo install
- cargo uninstall
- cargo search
- cargo publish
- cargo package
- cargo vendor
- cargo fetch
- cargo locate-project
- cargo read-manifest

说明每个命令的作用、参数、常见使用方式和实际开发场景。

## 3.3 Cargo 配置与工程管理

- Cargo.toml
- Cargo.lock
- Workspace
- Package
- Library Crate
- Binary Crate
- Features
- Optional Dependencies
- Build Dependencies
- Development Dependencies
- Target-specific Dependencies
- Profile
- Patch
- Replace
- Resolver
- Build Script
- build.rs
- .cargo/config.toml
- 环境变量
- Cargo 缓存
- 依赖版本管理
- 依赖冲突处理
- 工作空间依赖共享
- 多 Crate 项目组织

重点解释 Workspace 的实际使用方式，以及大型 Rust 项目如何组织多个 Crate。

# 四、Rust 标准库

建立完整的 Rust Standard Library 知识库。

重点覆盖：

## 4.1 集合类型

- Vec<T>
- VecDeque<T>
- LinkedList<T>
- HashMap<K, V>
- HashSet<T>
- BTreeMap<K, V>
- BTreeSet<T>
- BinaryHeap<T>

## 4.2 字符串与文本处理

- String
- str
- OsString
- OsStr
- CString
- CStr
- 字符串切片
- UTF-8
- Unicode
- 字符串编码转换
- 字符串格式化
- 正则表达式生态

## 4.3 文件与 IO

- std::fs
- std::io
- File
- BufReader
- BufWriter
- Read
- Write
- Seek
- 文件复制
- 文件遍历
- 目录操作
- 文件元数据
- 临时文件
- 标准输入输出
- 管道
- 缓冲 IO

## 4.4 时间与并发

- std::time
- Duration
- Instant
- SystemTime
- std::thread
- std::sync
- std::sync::atomic
- Channel
- Mutex
- RwLock
- Condvar
- OnceLock
- LazyLock

## 4.5 其他重要模块

- std::env
- std::process
- std::path
- std::net
- std::collections
- std::fmt
- std::error
- std::any
- std::mem
- std::ptr
- std::slice
- std::cell
- std::borrow
- std::marker
- std::future
- std::task
- std::panic

每个模块需要提供常用 API、典型使用场景和代码示例。

# 五、常用第三方 Crate

建立 Rust 生态常用 Crate 知识库。

不要仅仅列出库名，需要介绍其用途、核心 API、安装方式、使用示例、适用场景以及与同类库的区别。

## 5.1 序列化与数据处理

重点介绍：

- serde
- serde_json
- serde_yaml
- toml
- bincode
- postcard
- csv
- rmp-serde
- ron

## 5.2 错误处理与日志

- anyhow
- thiserror
- eyre
- color-eyre
- tracing
- tracing-subscriber
- log
- env_logger

介绍结构化日志、日志过滤、日志输出、链路追踪、错误上下文等实践。

## 5.3 命令行开发

- clap
- argh
- dialoguer
- inquire
- indicatif
- console
- colored
- owo-colors
- comfy-table
- ratatui

重点介绍如何使用 Rust 开发 CLI 工具，包括参数解析、交互式终端、进度条、终端 UI、配置文件和日志。

## 5.4 常用工具类库

- itertools
- rayon
- crossbeam
- parking_lot
- dashmap
- once_cell
- lazy_static
- bytes
- smallvec
- indexmap
- ahash
- regex
- glob
- walkdir
- ignore
- notify
- uuid
- ulid
- chrono
- time
- rand

## 5.5 HTTP 与网络请求

- reqwest
- ureq
- hyper
- tower
- tower-http
- axum
- tokio-tungstenite
- tungstenite
- socket2
- hickory-resolver

介绍 HTTP 请求、连接池、代理配置、超时、重试、WebSocket、DNS、TCP 和网络编程。

## 5.6 数据库

重点介绍：

- sqlx
- diesel
- sea-orm
- sea-query
- rusqlite
- mongodb
- redis
- deadpool
- bb8

介绍：

- SQLite
- MySQL
- PostgreSQL
- Redis
- MongoDB
- 数据库连接池
- ORM
- SQL 查询
- 事务
- 迁移
- 异步数据库访问
- 数据模型映射

## 5.7 配置管理

- config
- figment
- dotenvy
- envy
- toml
- serde

介绍多环境配置、环境变量、配置文件合并、配置校验和敏感配置管理。

# 六、异步编程与并发

这是 Rust 的重要应用领域，需要建立独立且完整的知识体系。

## 6.1 Rust 异步基础

- Future
- async / await
- Pin
- Poll
- Waker
- Context
- Executor
- Runtime
- 异步状态机
- Future 生命周期
- 异步函数
- 异步闭包相关能力
- 异步 Trait
- async move
- Send Future
- 非 Send Future
- 异步错误处理

## 6.2 Tokio

重点介绍 Tokio 的完整生态：

- tokio::main
- tokio::spawn
- JoinHandle
- JoinSet
- select!
- join!
- try_join!
- sleep
- timeout
- interval
- mpsc
- oneshot
- broadcast
- watch
- Mutex
- RwLock
- Semaphore
- Notify
- CancellationToken
- TcpListener
- TcpStream
- UdpSocket
- AsyncRead
- AsyncWrite
- tokio::fs
- tokio::process
- tokio::sync

介绍任务调度、任务取消、并发限制、背压、异步 IO 和 Runtime 配置。

## 6.3 并发编程

- 线程模型
- 线程池
- 消息传递
- 共享状态
- 锁竞争
- 死锁
- 原子操作
- 内存顺序
- 无锁编程
- Work Stealing
- 并行计算

重点介绍：

- rayon
- crossbeam
- flume
- parking_lot
- tokio

明确区分同步并发与异步并发，介绍两者的适用场景。

# 七、Web 后端开发

建立完整的 Rust Web 开发知识库。

## 7.1 Web 框架

重点介绍：

- Axum
- Actix Web
- Rocket
- Poem
- Warp

重点以 Axum + Tokio 作为主要示例技术栈，同时对比其他框架。

## 7.2 Web 开发基础

- HTTP 协议
- HTTP Method
- HTTP Status Code
- Request / Response
- Header
- Cookie
- Session
- CORS
- JSON
- RESTful API
- WebSocket
- SSE
- Multipart
- 文件上传下载
- 静态文件服务
- 中间件
- 路由
- 请求参数提取
- 错误响应
- 统一响应结构

## 7.3 后端工程实践

- 用户认证
- JWT
- OAuth2
- 密码哈希
- RBAC
- API 限流
- 请求日志
- 数据库连接池
- 缓存
- 消息队列
- 后台任务
- 定时任务
- 配置管理
- 优雅关闭
- 健康检查
- OpenAPI / Swagger
- API 文档生成
- 依赖注入与应用状态管理

## 7.4 Web 相关 Crate

- axum
- tower
- tower-http
- utoipa
- aide
- validator
- jsonwebtoken
- argon2
- bcrypt
- lettre
- rustls
- reqwest

# 八、系统编程与操作系统交互

Rust 不仅用于 Web 开发，还非常适合系统工具和底层程序开发。

建立专门的系统编程知识库。

## 8.1 操作系统交互

- 进程管理
- 线程管理
- 环境变量
- 命令执行
- 子进程通信
- 文件系统
- 文件监控
- 信号处理
- 进程间通信
- 管道
- Socket
- 系统信息获取
- 动态库加载
- 平台 API 调用

## 8.2 常用系统编程 Crate

- libc
- nix
- sysinfo
- windows
- windows-sys
- winapi（了解历史项目）
- notify
- sysinfo
- which
- dirs
- directories
- fs_extra
- memmap2
- daemonize
- interprocess

重点兼顾 Windows 平台开发，同时介绍 Linux 和 macOS 的差异。

## 8.3 Windows 开发

- Windows API
- Win32 API
- Windows 进程与线程
- Windows 文件系统
- 注册表
- Windows 服务
- 命名管道
- DLL
- COM 基础
- Windows 系统信息
- 进程管理
- 窗口管理
- 系统事件
- ETW 基础
- Windows SDK 与 Rust 绑定

介绍 windows-rs 生态，提供调用 Windows API 的完整示例。

# 九、FFI 与跨语言互操作

建立完整的 FFI 技术文档。

## 9.1 FFI 基础

- extern
- unsafe
- C ABI
- C-compatible 类型
- #[repr(C)]
- 指针传递
- 字符串传递
- 内存分配与释放
- 回调函数
- ABI 兼容性
- 错误处理
- 动态库与静态库

## 9.2 常见互操作方案

- Rust 调用 C
- Rust 调用 C++
- C 调用 Rust
- C++ 调用 Rust
- Rust 调用 Windows DLL
- Rust 与 Python 互操作
- Rust 与 Java 互操作
- Rust 与 C# 互操作
- Rust 与 Node.js 互操作

重点介绍：

- bindgen
- cbindgen
- cc
- cmake
- cxx
- autocxx
- pyo3
- maturin
- napi-rs
- jni
- uniffi

提供完整的双向调用示例，并解释内存所有权和异常安全问题。

# 十、WASM 与跨平台开发

## 10.1 WebAssembly

- WASM 基础
- WASI
- wasm32-unknown-unknown
- wasm32-wasip1
- wasm-bindgen
- wasm-pack
- js-sys
- web-sys
- wasm-bindgen-futures
- wasm-bindgen-test
- Trunk
- Leptos
- Yew
- Dioxus

介绍 Rust 编译 WASM、与 JavaScript 交互、浏览器调用以及 WASI 应用开发。

## 10.2 跨平台开发

- Windows
- Linux
- macOS
- Android
- iOS
- WebAssembly

介绍：

- 条件编译
- cfg
- target
- cross compilation
- target-specific dependencies
- 交叉编译工具链
- 平台差异处理
- 动态库与静态库
- 多平台构建
- CI 自动化构建

## 10.3 桌面应用开发

重点介绍 Rust 桌面开发生态：

- Tauri
- egui
- eframe
- iced
- Slint
- Dioxus Desktop
- winit
- wgpu

说明各框架的特点、架构、适用场景以及开发方式。

# 十一、图形学、游戏与多媒体

介绍 Rust 在图形学和游戏开发中的生态。

## 11.1 游戏开发

- Bevy
- Fyrox
- macroquad
- ggez
- Godot Rust GDExtension
- rapier
- avian

## 11.2 图形与渲染

- wgpu
- winit
- glow
- vulkano
- ash
- glam
- nalgebra

## 11.3 多媒体

- image
- ffmpeg-next
- symphonia
- rodio
- cpal
- opencv
- pixels

介绍图像处理、音频播放、视频处理、GPU 加速和图形渲染的基本实践。

# 十二、测试、调试与代码质量

建立完整的 Rust 工程质量保障知识库。

## 12.1 测试

- 单元测试
- 集成测试
- 文档测试
- Mock
- Test Fixture
- 参数化测试
- 属性测试
- 模糊测试
- Benchmark

重点介绍：

- cargo test
- rstest
- mockall
- proptest
- quickcheck
- criterion
- cargo-fuzz
- insta
- trybuild

## 12.2 调试

- rust-gdb
- rust-lldb
- LLDB
- GDB
- VS Code Rust Analyzer
- IntelliJ Rust
- CodeLLDB
- Visual Studio Code 调试配置
- 崩溃分析
- Backtrace
- Panic Hook
- 日志调试
- 异步任务调试

## 12.3 代码质量

- rustfmt
- clippy
- cargo check
- cargo audit
- cargo deny
- cargo outdated
- cargo machete
- cargo udeps（了解维护状态）
- cargo nextest
- cargo llvm-cov

介绍代码格式规范、静态分析、依赖安全审计、覆盖率分析和持续集成。

# 十三、性能优化与底层优化

建立 Rust 性能分析与优化知识库。

## 13.1 性能分析

- CPU Profiling
- Memory Profiling
- Heap Profiling
- Flamegraph
- Benchmark
- 火焰图分析
- 内存分配分析
- 锁竞争分析
- 异步性能分析

相关工具：

- cargo flamegraph
- criterion
- samply
- perf
- Valgrind
- heaptrack
- dhat
- tracy

## 13.2 性能优化

- 零拷贝
- 减少内存分配
- 引用传递
- SIMD
- 缓存友好设计
- 内存布局优化
- 内联
- LTO
- PGO
- 编译优化
- 并行计算
- 异步任务优化
- 锁竞争优化
- 数据结构选择
- 分支预测

## 13.3 Unsafe Rust 与底层优化

- 裸指针
- 内存对齐
- 内存布局
- MaybeUninit
- ManuallyDrop
- NonNull
- SIMD
- 原子操作
- 内存模型
- Undefined Behavior
- Miri
- Sanitizer

强调 Unsafe 代码的安全边界、正确性验证和维护成本。

# 十四、宏、元编程与编译器生态

重点介绍：

- macro_rules!
- 声明宏
- 过程宏
- Derive Macro
- Attribute Macro
- Function-like Macro
- proc_macro
- syn
- quote
- proc-macro2
- darling

介绍如何开发自己的 Rust 宏，以及宏在 ORM、序列化、Web 框架中的应用。

同时介绍：

- rustc
- rust-analyzer
- rustfmt
- clippy-driver
- MIR
- LLVM IR
- 编译错误分析
- 编译器诊断
- rustc 编译参数
- cargo expand

# 十五、Rust 项目工程化与架构设计

这一部分需要从实际项目出发，而不是只介绍语言知识。

## 15.1 项目架构

- 单 Crate 项目
- 多 Crate Workspace
- Library + Binary
- 分层架构
- 模块化设计
- Clean Architecture
- Hexagonal Architecture
- DDD 基础
- 依赖倒置
- Trait 抽象
- 领域模型
- Repository 模式
- Service 模式

## 15.2 工程实践

- 项目初始化
- 目录组织
- 配置管理
- 错误处理规范
- 日志规范
- 代码风格
- 依赖管理
- Feature 管理
- 版本管理
- 发布管理
- 语义化版本
- 文档维护
- API 兼容性
- Breaking Changes

## 15.3 CI/CD

介绍：

- GitHub Actions
- GitLab CI
- cargo test
- cargo fmt --check
- cargo clippy
- 跨平台编译
- 自动发布
- crates.io 发布
- 二进制打包
- Docker 构建
- 缓存优化

# 十六、Rust 开发生态与辅助工具

建立常用工具参考文档。

重点介绍：

- rustup
- Cargo
- rust-analyzer
- VS Code
- IntelliJ Rust
- cargo-edit
- cargo-watch
- cargo-expand
- cargo-audit
- cargo-deny
- cargo-nextest
- cargo-binstall
- cargo-generate
- cargo-make
- just
- cross
- bacon
- sccache
- cargo-chef
- Miri
- rust-script
- cargo-script（了解相关项目与维护状态）

介绍工具的安装、用途、配置和实际使用方式。

# 十七、官方文档与权威资料

知识库应优先以 Rust 官方资料和项目官方文档为依据。

核心参考资料：

1. Rust 官方网站：
   https://www.rust-lang.org/

2. The Rust Programming Language：
   https://doc.rust-lang.org/book/

3. Rust Reference：
   https://doc.rust-lang.org/reference/

4. Rust Standard Library：
   https://doc.rust-lang.org/std/

5. Rust by Example：
   https://doc.rust-lang.org/rust-by-example/

6. Rustonomicon：
   https://doc.rust-lang.org/nomicon/

7. The Cargo Book：
   https://doc.rust-lang.org/cargo/

8. Rust Edition Guide：
   https://doc.rust-lang.org/edition-guide/

9. Rust Compiler Development Guide：
   https://rustc-dev-guide.rust-lang.org/

10. Rust API Guidelines：
    https://rust-lang.github.io/api-guidelines/

11. Crates.io：
    https://crates.io/

12. docs.rs：
    https://docs.rs/

13. Rust RFC：
    https://github.com/rust-lang/rfcs

14. Rust Unstable Book：
    https://doc.rust-lang.org/unstable-book/

第三方框架和库应优先引用其官方文档、官方仓库和 docs.rs。

不要只根据博客文章或过时教程生成知识库。

# 十八、代码示例要求

所有知识文档都必须重视代码示例。

代码示例应尽可能满足以下要求：

1. 使用真实、可运行的 Rust 代码。
2. 明确标注文件名和代码所属模块。
3. 复杂示例需要展示完整上下文。
4. 适当提供 Cargo.toml 依赖配置。
5. 对重要 API 进行中文注释。
6. 解释代码运行结果。
7. 说明关键语法背后的原理。
8. 展示常见错误及修复方式。
9. 适当提供同步和异步两种实现。
10. 涉及不同 Rust Edition 或版本差异时，明确注明。

不要使用大量只有几行、没有实际意义的伪代码充数。

对于重要知识点，应尽量提供从基础到进阶的多个示例。

# 十九、知识库时效性与准确性

Rust 生态更新比较频繁，需要特别注意版本问题。

1. 以生成时最新的 Rust Stable 工具链为主要参考。
2. 优先采用当前稳定版 Rust Edition，重点覆盖 Rust 2024 Edition。
3. 兼顾 Rust 2018 和 Rust 2021 Edition 的兼容性与迁移知识。
4. 对 Nightly 特性单独标记，不要将实验性功能当成稳定功能。
5. 第三方 Crate 应核对当前版本、维护状态和官方文档。
6. 不要直接照搬多年前的 Cargo 配置和依赖版本。
7. 对已废弃、停止维护或存在更好替代方案的库进行标注。
8. 对存在多个替代方案的技术，说明各自优缺点。
9. 重要 API 应核对实际签名和使用方式。
10. 不确定的内容应明确标注，不要编造 API。

# 二十、AI Agent Skills 建设

除了技术文档，还需要利用 `gen-skill` 建立适合 Rust 开发的专用 Skills。

根据 Skill 的能力和当前工作区规范，优先建设以下能力：

- rust-project-init：Rust 项目初始化与工程结构设计
- rust-code-review：Rust 代码审查
- rust-refactor：Rust 代码重构
- rust-debug：Rust 错误诊断与调试
- rust-async：异步 Rust 开发
- rust-performance：性能分析与优化
- rust-unsafe-review：Unsafe Rust 安全审查
- rust-ffi：Rust FFI 与跨语言调用
- rust-wasm：Rust WASM 开发
- rust-web：Rust Web 后端开发
- rust-windows：Windows 系统编程
- rust-testing：Rust 测试与质量保障
- rust-dependency-audit：Crate 依赖分析与安全审计
- rust-documentation：Rust 文档编写

每个 Skill 应明确：

1. Skill 的适用场景。
2. 需要读取的知识文档。
3. 推荐工作流程。
4. 代码编写规范。
5. 常见问题处理方式。
6. 输出要求。
7. 安全注意事项。

避免生成大量内容重复、职责重叠的 Skill。

# 二十一、AI Agent 开发行为规范

为 Rust AI 开发工作区建立统一的开发规范。

AI Agent 在实际开发时应遵守以下原则：

1. 修改项目之前先检查现有目录结构、Cargo.toml、Cargo.lock 和项目文档。
2. 优先理解现有架构，不要无理由推翻原有设计。
3. 不要随意升级依赖版本或更改 Rust Edition。
4. 优先使用 Rust Stable 和成熟的 Crate。
5. 优先使用标准库能够解决的问题，避免不必要地引入第三方依赖。
6. 合理使用所有权、借用和生命周期，避免滥用 Clone。
7. 不要为了绕过借用检查器而随意引入 Unsafe。
8. 异步项目应明确 Runtime，避免混用不兼容的运行时。
9. 正确处理错误，不要在生产代码中滥用 unwrap 和 expect。
10. 新增依赖前先检查现有依赖是否已经具备相同能力。
11. 优先使用 cargo check 进行快速编译检查。
12. 修改完成后根据项目情况执行 cargo fmt、cargo clippy 和 cargo test。
13. 对无法验证的功能明确说明，不得声称测试通过。
14. 不要自动启动 GUI、桌面应用或其他长期运行的程序。
15. 不要执行 git reset --hard、强制推送或其他可能破坏现有工作的操作。
16. 不要未经确认修改全局 Rust 工具链配置。
17. Windows 环境下优先提供 PowerShell 7 可执行命令。
18. 对涉及 Unsafe、FFI、指针、内存管理的代码进行额外审查。

# 二十二、知识库维护与最终交付

生成工作区后，进行一次完整检查。

需要确保：

- Rust 基础语法覆盖完整。
- 所有权和生命周期知识足够深入。
- Cargo 命令与项目管理内容完整。
- 标准库常用模块有实际示例。
- 常用 Crate 有详细使用说明。
- Tokio 异步生态内容完整。
- Web、系统编程、FFI、WASM 等进阶领域均有覆盖。
- 测试、调试和性能分析工具介绍完整。
- AI Skills 能够实际辅助开发。
- 文档之间存在合理的关联。
- 不存在大量重复或相互矛盾的内容。
- 代码示例尽可能经过验证。

最终工作区需要提供：

1. 完整的 Rust 技术知识库。
2. Rust 开发规范。
3. Rust 专用 AI Skills。
4. 常用命令速查文档。
5. 常用 Crate 速查文档。
6. Rust 工程实践指南。
7. 官方文档与参考资料索引。
8. 项目结构说明。
9. 工作区版本记录。
10. 工作区生成和维护日志。

工作区的主入口文档应包含工作区版本号，方便以后识别版本和追踪更新。

记录生成过程中新增、修改、删除的文件，以及重要文档和 Skill 的用途。

如果某份文档超过 1000 行，应先评估是否需要按主题拆分或进行文档轮转，不要为了控制行数而破坏内容完整性。

生成过程中产生的临时文件、一次性脚本应在完成后清理；有长期复用价值的工具脚本可以保留。

生成的工作区文件应集中管理，避免在项目根目录堆积大量无关 Markdown 文件。

# 二十三、最终执行要求

请直接开始执行，不要只给我一份计划或建议。

按照以下顺序完成：

1. 读取 `gen-skill` Skill。
2. 检查当前工作区及已有规范。
3. 设计 Rust 知识库内容体系。
4. 使用 `gen-skill` 生成完整工作区。
5. 建立必要的 Rust 开发 Skills。
6. 检查生成的文档和代码示例。
7. 补充遗漏的知识点。
8. 检查文档之间的引用和关联。
9. 更新工作区版本与维护日志。
10. 输出最终生成结果和工作区使用说明。

如果生成任务较大，可以分阶段完成，但不能因为任务量较大就大幅删减知识内容。

最终交付应当是一套真正能够长期用于 Rust 学习、项目开发、调试和维护的 AI 工作区，而不是简单的 Rust 入门教程集合。