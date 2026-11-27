# Cargo 与 Workspace

Cargo 是 Rust 的包管理器与构建系统，负责依赖解析、编译、测试、文档与发布。本文聚焦 `Cargo.toml`、依赖管理、Workspace、features、构建脚本与 profile。

## Cargo.toml 基础

```toml
[package]
name = "myapp"
version = "0.1.0"
edition = "2024"
rust-version = "1.99"          # MSRV（最低支持 Rust 版本）
description = "example app"
license = "MIT OR Apache-2.0"

[dependencies]
serde = { version = "1", features = ["derive"] }
tokio = { version = "1", features = ["full"] }
thiserror = "2"

[dev-dependencies]
criterion = "0.5"

[build-dependencies]
cc = "1"
```

- `version` 使用 Cargo 语义化版本要求：`"1"` ≈ `^1`；`"1.2"` ≈ `^1.2`；`"=1.2.3"` 精确锁定。
- `Cargo.lock` 锁定实际解析版本。应用/二进制项目应提交；库项目通常不强制提交（按项目约定）。
- `cargo update` 只更新 `Cargo.lock`；不会轻易更改 `Cargo.toml` 的版本要求。

## 常用命令分组

```powershell
# 创建与检查
cargo new demo --bin
cargo init --lib
cargo check
cargo check --all-targets
cargo build --release

# 运行与测试
cargo run -- --arg
cargo test --workspace
cargo test -- --nocapture

# 依赖与元数据
cargo tree -i serde
cargo metadata --format-version 1
cargo locate-project
cargo read-manifest

# 质量与文档
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo doc --no-deps --open

# 发布与缓存
cargo package
cargo publish --dry-run
cargo fetch
cargo vendor
cargo clean
```

`cargo add serde --features derive` / `cargo remove serde` 需要 `cargo-edit` 能力（cargo 1.99 已内置 `cargo add`/`remove` 子命令，见 [工具链](toolchain.md)）。

## Features 与可选依赖

```toml
[features]
default = ["json"]
json = ["dep:serde_json"]
tls = ["dep:rustls"]

[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = { version = "1", optional = true }
rustls = { version = "0.23", optional = true }
```

```powershell
cargo build --no-default-features --features tls
```

`dep:` 语法抑制隐式 feature；避免可选依赖自动创建同名 feature。Feature 应保持可加性（additive），避免开启某 feature 后破坏其他功能。

## Workspace 组织

```toml
# 根目录 Cargo.toml
[workspace]
members = ["crates/*"]
resolver = "3"                  # Rust 2024 推荐 resolver = "3"

[workspace.package]
edition = "2024"
version = "0.1.0"
license = "MIT"

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
tokio = { version = "1", features = ["full"] }
```

```toml
# crates/api/Cargo.toml
[package]
name = "api"
version.workspace = true
edition.workspace = true

[dependencies]
serde.workspace = true
tokio.workspace = true
```

- `members` 可由 glob 指定；`exclude` 排除不参与构建的目录。
- `resolver = "2"` 改善 feature 统一；Rust 2024 默认 `resolver = "3"`。
- 共享依赖集中在 `[workspace.dependencies]`，避免版本漂移。
- `cargo build -p api` 只构建指定 crate；`cargo test --workspace` 测试全部成员。

典型多 crate 分层：`core`（领域模型）→ `domain`/`service`（业务）→ `infra`（数据库/外部服务）→ `api`/`cli`（入口）。依赖方向保持单向，见 [架构设计](architecture.md)。

## Profile 与编译优化

```toml
[profile.release]
opt-level = 3
lto = "thin"
codegen-units = 1
panic = "abort"
strip = true

[profile.dev]
debug = 2
```

`panic = "abort"` 减小体积但取消栈展开，不能用于需要 catch_unwind 的场景。性能相关详见 [性能优化](performance-optimization.md)。

## Patch、Replace 与 source

```toml
[patch.crates-io]
some-crate = { path = "../vendor/some-crate" }

[replace]
"some-crate:1.2.3" = { path = "../vendor/some-crate" }
```

`patch` 用于临时替换依赖来源（本地修复、fork）；`replace` 是旧机制，优先用 `patch`。发布到 crates.io 时不能使用 path 依赖（除非配合 version 且用于本地开发）。

## build.rs 与环境变量

```rust
// build.rs：编译前执行，生成代码或探测环境
fn main() {
    println!("cargo:rustc-env=BUILD_TIME=placeholder");
    println!("cargo:rerun-if-changed=build.rs");
}
```

构建脚本通过 `println!("cargo:...")` 与 Cargo 通信；`cargo:rerun-if-changed` 控制重跑条件，避免每次全量重建。

`.cargo/config.toml` 可配置 target、runner、注册表镜像等：

```toml
[build]
target = "x86_64-pc-windows-msvc"

[alias]
checkall = "check --workspace --all-targets"
```

## 依赖冲突处理

1. `cargo tree -d` 查看重复版本。
2. 判断能否统一到同一主版本（semver 兼容）。
3. 需要临时修复时用 `[patch.crates-io]`。
4. 检查 MSRV 与 feature 组合：`cargo check --no-default-features`。

## 常见坑

| 现象 | 原因 | 修复 |
|---|---|---|
| `failed to select a version` | 版本要求冲突 | `cargo tree` 定位后统一版本或 patch |
| Feature 不生效 | 依赖未启用对应 feature | 检查 `features = [...]` 与 `dep:` 语法 |
| 循环依赖 | crate 之间互相引用 | 提取公共 crate 或调整分层 |
| Workspace 成员被重复编译 | feature 未统一 | 使用 `resolver = "3"` 与共享依赖 |
| 发布时 path 依赖报错 | crates.io 不允许纯 path 依赖 | 同时提供 `version` 或使用 patch |

## 参考

- [The Cargo Book](https://doc.rust-lang.org/cargo/)
- [Cargo Reference](https://doc.rust-lang.org/cargo/reference/)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
