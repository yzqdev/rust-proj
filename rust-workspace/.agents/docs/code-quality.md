# 代码质量与调试

代码质量体系由格式化、静态分析、依赖审计、覆盖率、测试运行器和 CI 检查组成；调试体系由编译器诊断、日志、断点调试与 panic 分析组成。

## rustfmt

```powershell
cargo fmt --all
cargo fmt --all -- --check    # CI 中检查格式
```

`rustfmt.toml` 可配置缩进、最大宽度等；团队项目通常只保留少量配置，避免风格争议。

## clippy

```powershell
cargo clippy --workspace --all-targets -- -D warnings
```

clippy 捕获常见非惯用写法与潜在 bug，如不必要的 clone、错误的 comparator、可疑的 `map` 用法。`-D warnings` 在 CI 中把警告视为错误。对个别误报可用 `#[allow(clippy::lint_name)]` 并说明原因。

## 其他质量工具

```powershell
cargo check --workspace --all-targets    # 快速检查所有目标
cargo audit                              # 依赖安全审计（cargo-audit）
cargo deny check                         # 许可证与来源策略（cargo-deny）
cargo outdated                           # 依赖陈旧检查
cargo machete                            # 未使用依赖检查
cargo nextest run                        # 并行、隔离测试运行器
cargo llvm-cov --html                    # 覆盖率（需 llvm-tools-preview）
```

工具安装与维护状态见 [开发工具](dev-tools.md) 与 [官方资料索引](references-official.md)。`cargo udeps` 需 nightly，维护状态不稳定，优先用 cargo-machete 或 cargo-deny 的 unused 能力。

## 调试

### 编译器诊断

- 从第一处错误开始修；后续错误常由前面的类型错误引起。
- 使用 `cargo check` 快速迭代；`cargo build` 用于最终验证。
- `RUST_BACKTRACE=1` 打印 panic 调用栈。

### 断点调试

| 平台/工具 | 说明 |
|---|---|
| VS Code + CodeLLDB | 常用组合，支持 Rust 符号与断点 |
| rust-lldb / rust-gdb | 包装 LLDB/GDB，加载 Rust 格式化脚本 |
| IntelliJ Rust | IDE 内置调试 |
| Visual Studio | Windows/MSVC 场景可用 |

VS Code `launch.json` 示例：

```json
{
  "type": "lldb",
  "request": "launch",
  "name": "Debug bin",
  "program": "${workspaceFolder}/target/debug/myapp",
  "args": [],
  "cwd": "${workspaceFolder}"
}
```

### panic 与日志调试

```rust
fn main() {
    std::panic::set_hook(Box::new(|info| {
        eprintln!("panic hook: {info}");
    }));
    let v: Vec<i32> = vec![1];
    println!("{:?}", v.get(1)); // None，不 panic
}
```

结构化日志用 `tracing`（见 [错误处理与日志 Crate](crates-logging-errors.md)）；异步任务调试用 `tokio-console` 观察任务状态、等待时间与资源占用。

## CI 检查建议

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo audit
```

跨平台项目增加 `cargo check --target <triple>`。CI 细节见 [工程实践](engineering-practices.md)。

## 常见坑

| 现象 | 原因 | 修复 |
|---|---|---|
| clippy 误报 | 上下文缺失 | 局部 allow + 注释原因 |
| 调试信息缺失 | release 默认去符号 | dev profile 调试或用 `debug = true` |
| panic 无栈 | 未设置 RUST_BACKTRACE | 设置环境变量 |
| 覆盖率与测试不匹配 | 未包含 doc test/集成测试 | 配置 llvm-cov 范围 |
| 异步任务无法观察 | 日志粒度不足 | 加 tracing span 或使用 tokio-console |

## 参考

- [clippy 文档](https://doc.rust-lang.org/clippy/)
- [cargo-nextest](https://nexte.st/)
- [tokio-console](https://github.com/tokio-rs/console)
