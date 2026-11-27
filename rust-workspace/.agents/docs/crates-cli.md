# 命令行（CLI）crate

## 概念与用途

- `clap`：功能完整的参数解析器，支持 derive、子命令、help/version、shell 补全（需 `clap_complete`，待核实版本）。
- `argh`：极简 derive 解析，启动快、依赖少，适合内部小工具。
- 交互：`dialoguer`（选择/确认/密码）、`inquire`（更丰富的表单）、`console`（终端样式与进度原语）、`indicatif`（进度条/spinner）。
- 输出：`colored` / `owo-colors` 上色，`comfy-table` 表格；`ratatui` 全屏 TUI（需终端状态管理）。

## 核心 API/配置

- `clap::Parser` + `#[command(...)]` / `#[arg(...)]`；子命令用 `#[derive(Subcommand)]`。
- `clap` feature：`derive`、`env`、`cargo`（从 Cargo.toml 读版本）；需要大小写/别名用 `visible_alias`。
- `indicatif::{ProgressBar, ProgressStyle}`；`pb.set_style(ProgressStyle::with_template("{bar:40} {pos}/{len}")?...)`（模板语法以 docs.rs 为准）。
- `dialoguer::Input::<String>::new().with_prompt("名称").interact()?`。
- `ratatui` 采用立即模式：每帧用 `Frame` 绘制 widget，` crossterm` 作为 backend（版本组合待核实）。

## Cargo.toml 依赖片段

```toml
[dependencies]
clap = { version = "4", features = ["derive", "env", "cargo"] }
# argh = "0.1"
dialoguer = { version = "0.11", features = ["password"] } # password 需系统 keyring 时另行核实
indicatif = "0.17"
console = "0.15"
owo-colors = "4"
comfy-table = "7"
# ratatui = "0.29"   # 以 docs.rs 为准
# crossterm = "0.28"
```

## 可运行示例（中文注释）

```rust
use clap::{Parser, Subcommand};
use indicatif::{ProgressBar, ProgressStyle};
use owo_colors::OwoColorize;

#[derive(Debug, Parser)]
#[command(name = "demo", version, about = "演示 CLI")]
struct Cli {
    /// 输入文件
    #[arg(short, long)]
    input: String,
    /// 详细输出，也可用环境变量 DEMO_VERBOSE
    #[arg(short, long, env = "DEMO_VERBOSE")]
    verbose: bool,
    #[command(subcommand)]
    command: Option<Cmd>,
}

#[derive(Debug, Subcommand)]
enum Cmd {
    /// 统计行数
    Count,
    /// 输出大写内容
    Upper,
}

fn main() {
    let cli = Cli::parse();
    if cli.verbose {
        println!("{}", "verbose 已开启".blue());
    }
    let pb = ProgressBar::new(3);
    pb.set_style(ProgressStyle::with_template("{bar:20} {pos}/{len}").unwrap());
    for step in 0..3 {
        // 模拟逐项处理
        std::thread::sleep(std::time::Duration::from_millis(50));
        match &cli.command {
            Some(Cmd::Count) => println!("第 {step} 项：统计"),
            Some(Cmd::Upper) => println!("第 {step} 项：大写"),
            None => println!("第 {step} 项：默认"),
        }
        pb.inc(1);
    }
    pb.finish_with_message(format!("处理完成: {}", cli.input));
}
```

## 常见坑与修复

- `clap` 的 `--version` 需要 `version` feature 或在 `#[command(version)]` 中显式给值；启用 `cargo` feature 可自动读 `CARGO_PKG_VERSION`。
- `env = "X"` 需要 `env` feature；缺失时编译期报未知字段。
- `arg` 的 `short` 与已有的全局短选项冲突会在运行时 panic；启动测试用 `Cli::try_parse_from` 覆盖冲突场景。
- `dialoguer` 在非 TTY（CI/重定向 stdin）会失败；提供非交互 fallback（环境变量或 `--yes`）。
- `indicatif` 进度条默认写到 stderr，与 `println!` 交错；用 `pb.println(...)` 输出中间信息。
- `owo-colors` 默认可能按 tty 检测禁用颜色；强制颜色需按文档启用对应 feature（待核实具体 feature 名）。
- `ratatui` 退出时必须恢复终端 raw mode，否则终端显示异常；用 `EnableRawMode` 的 RAII 守卫。

## 与其他方案对比

- `clap` vs `argh`：前者功能全、二进制体积较大；后者适合参数少、追求编译速度的工具。
- `dialoguer` vs `inquire`：前者单字段交互简洁；后者支持表单与校验，复杂输入体验更好。
- `colored` vs `owo-colors`：后者零依赖/轻量，前者 API 更传统；仅上色优先 `owo-colors`。
- `comfy-table` vs `ratatui`：前者静态表格输出；后者全屏交互应用，学习成本高。
- 参数结构与配置合并见 [配置管理](crates-config.md)，退出码与错误展示见 [日志与错误处理](crates-logging-errors.md)。

## 官方文档

- https://docs.rs/clap / https://docs.rs/argh
- https://docs.rs/dialoguer / https://docs.rs/inquire / https://docs.rs/indicatif / https://docs.rs/console
- https://docs.rs/owo-colors / https://docs.rs/colored / https://docs.rs/comfy-table / https://docs.rs/ratatui
- 相关：[工具链](toolchain.md)、[开发效率工具](dev-tools.md)
