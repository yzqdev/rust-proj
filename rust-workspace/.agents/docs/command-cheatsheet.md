# 命令速查

本文件集中列出 Rust 日常命令。详细解释见 [工具链](toolchain.md)、[Cargo 与 Workspace](cargo-workspace.md)、[测试](testing.md)、[代码质量](code-quality.md)。Windows 环境使用 PowerShell 7（`pwsh`），Linux/macOS 去掉 `.exe` 差异即可。

## rustup

```powershell
rustup show
rustup update
rustup default stable
rustup toolchain install nightly
rustup override set nightly
rustup component add rustfmt clippy rust-src
rustup target add wasm32-unknown-unknown
rustup target list --installed
```

## Cargo 基础

```powershell
cargo new app --bin
cargo new lib --lib
cargo init
cargo check
cargo check --workspace --all-targets
cargo build
cargo build --release
cargo run
cargo run --example demo
cargo clean
```

## 测试与质量

```powershell
cargo test
cargo test -- --nocapture
cargo test -p mycrate
cargo test --doc
cargo fmt --all
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo audit
cargo deny check
cargo nextest run
cargo llvm-cov --html
```

## 依赖与元数据

```powershell
cargo add serde --features derive
cargo remove serde
cargo update
cargo update -p serde
cargo tree
cargo tree -d
cargo tree -i tokio
cargo metadata --format-version 1
cargo locate-project
cargo read-manifest
cargo fetch
cargo vendor
```

## 文档与发布

```powershell
cargo doc --no-deps --open
cargo package
cargo publish --dry-run
cargo publish
```

## Workspace

```powershell
cargo build -p api
cargo test --workspace
cargo check --all-features
cargo check --no-default-features
```

## 调试与环境变量

```powershell
$env:RUST_BACKTRACE = "1"       # PowerShell 7
cargo run
$env:RUST_LOG = "debug"
```

Linux/macOS（bash）：

```bash
RUST_BACKTRACE=1 cargo run
RUST_LOG=debug cargo run
```

## 目标平台与交叉编译

```powershell
rustup target list --installed
rustup target add wasm32-unknown-unknown
cargo build --target wasm32-unknown-unknown
cargo check --target x86_64-pc-windows-msvc
```

## 常用工具快捷键

```powershell
cargo watch -x check        # cargo-watch
cargo expand                # cargo-expand
bacon                       # 后台检查工具
just build                  # just 任务运行器
```

## 参考

- [The Cargo Book: Commands](https://doc.rust-lang.org/cargo/commands/)
- [rustup 命令文档](https://rust-lang.github.io/rustup/commands.html)
