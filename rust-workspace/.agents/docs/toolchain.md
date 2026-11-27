# Rust 工具链

本文覆盖 rustup、rustc、cargo、工具链与 Edition 管理。本机实测：Rust 1.99.1 stable（x86_64-pc-windows-msvc），cargo 1.99.1，默认工具链 `stable-x86_64-pc-windows-msvc`，已安装目标 `x86_64-pc-windows-msvc`、`wasm32-unknown-unknown`。

## rustup：安装与版本管理

```powershell
# PowerShell 7（pwsh）示例；Linux/macOS 去掉 .exe 与路径差异
rustup show                        # 查看已安装工具链与目标
rustup toolchain list              # 列出工具链
rustup toolchain install stable    # 安装 stable
rustup toolchain install nightly   # 安装 nightly（单独标注实验特性）
rustup default stable              # 设置默认工具链
rustup override set nightly        # 当前目录覆盖工具链
rustup update                      # 更新所有工具链
rustup uninstall nightly           # 卸载工具链
```

通道：`stable`（推荐日常使用）、`beta`、`nightly`。Nightly 特性必须单独标注，不作为稳定功能写入项目规范。

组件与目标：

```powershell
rustup component add rustfmt clippy rust-src rust-analyzer
rustup target add wasm32-unknown-unknown
rustup target list --installed
rustup target remove wasm32-unknown-unknown
```

常用组件：`rustfmt`、`clippy`、`rust-src`（rust-analyzer 跳转标准库源码）、`llvm-tools-preview`（coverage/profiling）、`rust-docs`。

## rust-toolchain.toml

项目可固定工具链，避免团队成员版本漂移：

```toml
[toolchain]
channel = "1.99.1"
components = ["rustfmt", "clippy", "rust-src"]
targets = ["x86_64-pc-windows-msvc", "wasm32-unknown-unknown"]
profile = "minimal"
```

优先级：显式环境变量 `RUSTUP_TOOLCHAIN` > `rust-toolchain.toml` > `rustup override` > 默认工具链。修改工具链属于环境相关变更，需用户确认。

## Edition

Rust 2024 是当前稳定 Edition；2018/2021 仍被支持。迁移要点：

```powershell
cargo fix --edition      # 自动修复大部分迁移问题
cargo check              # 验证迁移结果
```

- 2018：引入 edition-aware 路径、`dyn Trait`、禁止裸 `impl Trait` 作为参数歧义。
- 2021：数组 `IntoIterator` 语义变化、闭包捕获更精确、Panic 消息格式变化。
- 2024：`use` 外部 crate 路径规则、`gen` 关键字、unsafe 属性/作用域相关变化；细节以 [Edition Guide](https://doc.rust-lang.org/edition-guide/) 为准。

不要随意升级 Edition：先检查 `Cargo.toml` 的 `edition` 字段与依赖兼容性。

## rustc 与编译流程

```powershell
rustc --version --verbose
rustc -O --edition 2024 src/main.rs -o app.exe
```

流程：源码 → HIR/MIR → LLVM IR → 机器码。LLVM 负责大量优化；`rustc` 负责类型检查、借用检查、单态化。常用诊断：`RUST_BACKTRACE=1` 查看 panic 栈；`RUSTFLAGS="-C debuginfo=2"` 增强调试信息。

## Cargo 命令速览

```powershell
cargo new myapp --bin          # 新建二进制 crate
cargo new mylib --lib          # 新建库 crate
cargo init                     # 在当前目录初始化
cargo check                    # 快速类型检查，不产出可执行文件
cargo build                    # 编译（debug）
cargo build --release          # 发布构建
cargo run                      # 编译并运行
cargo test                     # 运行测试
cargo fmt                      # 格式化
cargo clippy -- -D warnings    # 静态检查并把警告视为错误
cargo doc --open               # 生成并打开文档
cargo tree                     # 依赖树
cargo update                   # 更新依赖到允许范围内的新版
```

完整命令说明见 [Cargo 与 Workspace](cargo-workspace.md) 与 [命令速查](command-cheatsheet.md)。

## 环境变量与目标

- `CARGO_TARGET_DIR`：统一构建输出目录。
- `RUSTFLAGS`：传递 rustc 参数，如 `-C target-cpu=native`。
- `RUST_BACKTRACE=1`：panic 时打印栈。
- `RUST_LOG`：日志过滤（配合 `tracing-subscriber`/`env_logger`）。
- `CARGO_HTTP_PROXY` / `HTTPS_PROXY`：代理场景按需设置；本机代理配置未记录，先探测再写。

## 常见坑

| 现象 | 原因 | 修复 |
|---|---|---|
| `linking with cc failed` | 目标平台链接器缺失 | 安装 VS Build Tools 或切换 MSVC target |
| `can't find crate for std` | 目标未安装 | `rustup target add <target>` |
| 工具链突然变化 | 目录中有 `rust-toolchain.toml` 或 override | `rustup show` 检查来源 |
| Nightly 功能在 stable 报错 | 特性未稳定 | 使用 nightly 并加 `#![feature(...)]`，或换稳定替代 |
| 依赖要求更高 Rust 版本 | MSRV 不匹配 | 锁定旧版本或升级工具链（需确认） |

## 参考

- [rustup 文档](https://rust-lang.github.io/rustup/)
- [The Cargo Book](https://doc.rust-lang.org/cargo/)
- [Rust Edition Guide](https://doc.rust-lang.org/edition-guide/)
