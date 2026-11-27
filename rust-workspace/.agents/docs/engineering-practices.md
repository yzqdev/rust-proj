# 工程实践

工程实践覆盖项目初始化、目录组织、配置管理、依赖与版本策略、发布兼容性、CI/CD 和日常开发流程。它回答“一个 Rust 项目如何长期维护”，而不是语言特性本身。

## 项目初始化

```powershell
# 二进制项目
cargo new myapp --bin
cd myapp

# 库项目
cargo new mylib --lib
```

初始化后按需补充：

- `rust-toolchain.toml`：固定工具链（Rust 1.99.1 stable 或团队约定版本）。
- `Cargo.toml`：填写 edition 2024、rust-version、license、description。
- `.gitignore`：忽略 `target/`、`Cargo.lock`（库项目按约定）、`.ai-workspace/`。
- `README.md`：用途、构建命令、示例。
- `.github/workflows/ci.yml`：基础检查流程。

## 目录组织约定

```text
project/
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── src/
│   ├── main.rs          # 二进制入口
│   ├── lib.rs           # 库入口
│   ├── config.rs
│   ├── error.rs
│   ├── domain/
│   ├── infrastructure/
│   └── api/
├── tests/               # 集成测试
├── benches/             # criterion benchmark
├── examples/            # 示例程序
└── docs/                # 项目文档（可选）
```

模块化原则：一个模块只做一件事；公开 API 集中在 `lib.rs`；跨模块共享类型放 `model.rs` 或 `domain/`。

## 配置管理

- 简单配置：环境变量 + `dotenvy`，用 `std::env::var`。
- 结构化配置：`config`/`figment` + serde，支持文件合并与多环境。
- 敏感配置：环境变量或 secrets manager，不提交到仓库。
- 配置校验：在启动时反序列化到强类型结构并校验，失败即退出。

示例配置结构：

```rust
#[derive(serde::Deserialize, Clone)]
pub struct AppConfig {
    pub bind_addr: String,
    pub database_url: String,
    pub log_level: String,
}
```

详见 [配置管理 Crate](crates-config.md)。

## 依赖与版本管理

1. 新增依赖先确认标准库或现有依赖是否具备能力。
2. 检查 crate 的维护状态、MSRV、feature 与许可证。
3. 应用项目提交 `Cargo.lock`，库项目按生态约定。
4. 升级依赖用 `cargo update -p crate` 或 `cargo add crate@version`，逐项验证。
5. 使用 `cargo tree -d` 检查重复版本；用 `cargo audit`/`cargo deny` 审计。

依赖审计见 [依赖审计 Skill](../skills/rust-dependency-audit/SKILL.md)。

## Feature 与版本策略

- Feature 保持可加性；避免启用 A 后让 B 语义变化。
- 语义化版本（SemVer）：破坏性变更递增 major；新增兼容功能递增 minor；修复递增 patch。
- 0.x 版本每次 minor 都可能破坏兼容，使用前锁定版本。
- Breaking changes 需要迁移说明与 CHANGELOG。

## 发布管理

```powershell
cargo package --allow-dirty
cargo publish --dry-run
cargo publish
```

发布前检查：`README.md`、license、文档可用性、`cargo doc --no-deps`、示例可编译。二进制发布用 `cargo build --release` 产物 + 打包脚本；平台矩阵见 [跨平台开发](cross-platform.md)。

## CI/CD

```yaml
name: ci
on: [push, pull_request]
jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy
      - run: cargo fmt --all -- --check
      - run: cargo clippy --workspace --all-targets -- -D warnings
      - run: cargo test --workspace
```

扩展步骤：`cargo audit`、`cargo deny check`、交叉编译 `cargo check --target`、发布 job（给 tag 或 release 触发）。缓存 `~/.cargo` 与 `target/` 提升速度。

## 日常开发流程

1. 读取 `AGENTS.md`、环境文档与已知坑。
2. 检查 `git status`、`Cargo.toml`、目录结构。
3. 小步修改，先 `cargo check`。
4. 完成后 `cargo fmt`、`cargo clippy`、`cargo test`。
5. 更新文档与工作日志；说明验证结果。

## 参考

- [The Cargo Book](https://doc.rust-lang.org/cargo/)
- [Semantic Versioning](https://semver.org/)
- [GitHub Actions 文档](https://docs.github.com/actions)
