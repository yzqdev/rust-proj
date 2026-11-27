# 开发效率工具（cargo / IDE / 辅助命令）

## 概念与用途

本机环境：Rust 1.99.1 stable + cargo 1.99.1，Windows 10，PowerShell 入口为 `pwsh`（禁止 `powershell` 5.1）。Rust 2024 Edition 为当前稳定版 Edition；2018/2021 迁移见 [语言基础](language-basics.md)。工具链与 Edition 背景见 [工具链](toolchain.md)。

## 核心 API/配置

安装类（`cargo install` 需要网络，按实际可用性执行）：

```powershell
cargo install cargo-edit          # cargo add/rm/upgrade
cargo install cargo-watch         # 文件变化自动重编译/测试
cargo install cargo-expand        # 展开宏
cargo install cargo-audit         # 安全公告检查
cargo install cargo-deny          # 依赖策略/许可证检查
cargo install cargo-nextest       # 并行测试运行器
cargo install cargo-binstall      # 二进制安装（避免从源码编译）
cargo install cargo-generate      # 模板生成项目
cargo install cargo-make          # 任务编排
cargo install just                # 命令运行器（非 cargo 插件）
cargo install cross               # 容器化交叉编译（本机 Docker 未安装，不可用）
cargo install bacon               # 后台编译/检查
cargo install cargo-script        # 单文件脚本运行（维护状态待核实）
```

编译加速：

- `sccache`：缓存编译产物，`RUSTC_WRAPPER=sccache`；本机是否已安装待核实。
- `cargo-chef`：Docker 构建层缓存（本机 Docker 未安装，仅作了解）。

Miri / rust-script：

- `cargo +nightly miri test`：nightly-only，标注 `cargo +nightly`；安装见 [Unsafe 与底层](unsafe-low-level.md)。
- `rust-script` / `cargo-script`：运行单文件 Rust 脚本，工具维护状态待核实；先用 `cargo --list` 确认已安装子命令。

## 工具用途速查

| 工具 | 用途 | 典型命令 |
|---|---|---|
| rustup | 管理工具链/target | `rustup show`、`rustup target add wasm32-unknown-unknown` |
| Cargo | 构建/依赖/测试 | `cargo check`、`cargo test`、`cargo tree` |
| rust-analyzer | IDE 语义分析 | VS Code 扩展 |
| VS Code | 轻量 IDE | `rust-analyzer` + `CodeLLDB` |
| IntelliJ Rust | JetBrains IDE | 插件（版本按 IDE 核实） |
| cargo-edit | 依赖编辑 | `cargo add serde --features derive` |
| cargo-watch | 自动重跑 | `cargo watch -x test` |
| cargo-expand | 宏展开 | `cargo expand` |
| cargo-audit | 漏洞扫描 | `cargo audit` |
| cargo-deny | 许可证/重复依赖 | `cargo deny check` |
| cargo-nextest | 快速测试 | `cargo nextest run` |
| cargo-binstall | 二进制安装 | `cargo binstall cargo-nextest` |
| cargo-generate | 模板 | `cargo generate --git <url>` |
| cargo-make / just | 任务编排 | `cargo make build` / `just test` |
| cross | 交叉编译 | 需 Docker（本机不可用） |
| bacon | 后台检查 | `bacon check` |
| sccache | 编译缓存 | `RUSTC_WRAPPER=sccache cargo build` |

## 可运行示例（中文注释）

```powershell
# pwsh 中设置环境变量（不要使用 Windows PowerShell 5.1）
$env:RUST_LOG = "demo=debug"
cargo run --bin demo

# 快速迭代：保存后自动运行测试
cargo watch -x "test --lib"

# 依赖审计与宏展开
cargo audit
cargo expand --lib | Out-File -Encoding utf8 expanded.rs

# 测试运行器与依赖树
cargo nextest run
cargo tree -i serde
```

`justfile` 示例（`just` 的配置文件，非 Rust 代码）：

```make
# 格式检查与测试一键执行
check:
    cargo fmt --all -- --check
    cargo clippy --all-targets -- -D warnings
    cargo test --workspace
```

## 常见坑与修复

- `cargo install` 从源码编译很慢；优先 `cargo binstall`（需该工具已安装且网络可用）。
- 子命令已安装仍报 `no such command`：确认 `~/.cargo/bin` 在 PATH 中；Windows 新开终端生效。
- `cargo expand` 输出可能巨大；重定向到文件再查。
- `cargo-audit` 需要更新 advisory DB；离线环境会失败。
- `cargo-deny` 需 `deny.toml` 配置许可证白名单；默认策略可能拒绝常用许可证。
- `sccache` 对增量编译有替代关系；同时开启可能收益有限。
- `cross` 依赖 Docker；本机 Docker 未安装，命令会失败，不要写入 CI 默认流程。
- `just` 不是 cargo 子命令，安装后命令名是 `just`。
- 平台脚本用 `pwsh`；`powershell` 5.1 语法（如 `;` 与管道编码）行为不同。

## 与其他方案对比

- `cargo watch` vs `bacon`：前者通用重跑命令；后者专注持续检查状态展示。
- `cargo-make` vs `just`：前者与 cargo 集成紧、跨平台抽象多；后者语法简单、启动快。
- `cargo-audit` vs `cargo-deny`：前者聚焦漏洞公告；后者覆盖许可证/来源/重复依赖策略。
- `nextest` vs `cargo test`：前者并行与失败隔离更好；后者零安装。
- Rust 2024 / Edition 迁移见 [工具链](toolchain.md)、[语言基础](language-basics.md)；测试见 [测试](testing.md)。

## 官方文档

- https://doc.rust-lang.org/cargo/ / https://rustup.rs/
- https://rust-analyzer.github.io/ / https://code.visualstudio.com/docs/languages/rust
- https://github.com/killercup/cargo-edit / https://github.com/watchexec/cargo-watch / https://dtolnay.github.io/rust-expanded/
- https://github.com/rustsec/rustsec/tree/main/cargo-audit / https://embarkstudios.github.io/cargo-deny/ / https://nexte.st/
- 相关：[工具链](toolchain.md)、[代码质量](code-quality.md)、[Cargo 工作区](cargo-workspace.md)
