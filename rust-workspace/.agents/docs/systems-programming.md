# 系统编程（进程、文件、IPC、平台差异）

## 概念与用途

系统编程关注 Rust 标准库 `std::process`、`std::env`、文件系统 API，以及跨平台 crate：`libc`（C ABI 常量/函数）、`nix`（Unix 系统调用封装）、`sysinfo`（系统信息）、`which`（查找可执行文件）、`dirs`（标准目录）、`fs_extra`（高级文件操作）、`memmap2`（内存映射）、`interprocess`（命名管道/共享内存等 IPC）。

本机为 Windows 10 + Rust 1.99.1 stable（x86_64-pc-windows-msvc），所有示例必须能在该目标上编译；Unix 专属 API 用 `#[cfg(unix)]` 标注。

## 核心 API/配置

- 进程：`std::process::{Command, Stdio}`；`command.output()` 捕获输出，`status()` 仅拿退出码；`spawn()` 后需 `wait()` 避免僵尸进程。
- 环境变量：`std::env::{var, var_os, set_var, current_dir}`；Windows 环境变量大小写不敏感，Linux 敏感。
- 文件监控：用 `notify` 跨平台 watcher，见 [工具 crate](crates-utilities.md)。
- 信号：Unix 用 `nix::sys::signal`，Windows 控制台用 `ctrlc` crate 或 `tokio::signal`；API 差异大。
- IPC：`interprocess` 提供命名管道等；Windows 命名管道原生、Unix 域套接字路径长度有限制（108 字节左右，待核实）。
- `memmap2::MmapOptions::new().map(&file)` 创建只读映射；写映射需 `.map_mut`， unsafe 边界见 [Unsafe 与底层](unsafe-low-level.md)。
- `sysinfo::{System, Pid}`；`dirs::config_dir()` 返回平台标准配置路径。

## Cargo.toml 依赖片段

```toml
[target.'cfg(unix)'.dependencies]
nix = { version = "0.29", features = ["signal", "process"] }  # 以 docs.rs 为准

[dependencies]
libc = "0.2"
sysinfo = "0.35"
which = "7"
dirs = "6"
fs_extra = "1"
memmap2 = "0.9"
interprocess = "2"
notify = "8"
```

## 可运行示例（中文注释）

```rust
use std::{env, fs::File, io::Read, process::Command};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1) 读取环境变量，缺失时用默认值（Windows/Linux 均适用）
    let home = env::var("USERPROFILE").or_else(|_| env::var("HOME")).unwrap_or_default();
    println!("用户目录: {home}");

    // 2) 执行外部命令并捕获 stdout；Windows 使用 cmd /c，Unix 使用字符串参数
    let output = if cfg!(windows) {
        Command::new("cmd").args(["/C", "echo hello"]).output()?
    } else {
        Command::new("echo").arg("hello").output()?
    };
    println!("退出码: {:?}, stdout: {}", output.status.code(), String::from_utf8_lossy(&output.stdout));

    // 3) 逐行读取文件，避免一次性载入大文件
    let mut text = String::new();
    match File::open("data.txt") {
        Ok(mut f) => { f.read_to_string(&mut text)?; println!("行数: {}", text.lines().count()); }
        Err(e) => eprintln!("打开文件失败: {e}"),
    }

    // 4) 平台标准配置目录（见 dirs crate）
    if let Some(dir) = dirs::config_dir() {
        println!("配置目录: {}", dir.display());
    }
    Ok(())
}
```

## 常见坑与修复

- Windows 上 `Command::new("python")` 可能命中 Microsoft Store 别名；用 `which` 解析真实路径或显式 `.exe`。
- 环境变量名大小写：Windows 不敏感但跨平台代码应统一大写。
- `Command::output()` 会缓冲全部输出；长输出场景用 `spawn()` + `stdout(Stdio::piped())` 流式读取。
- `nix` crate 在 Windows 上编译失败；必须放在 `[target.'cfg(unix)'.dependencies]` 或加 `#[cfg(unix)]` 门控。
- `memmap2` 映射的文件在映射存活期间不可被截断；多线程写映射需同步协议，否则数据竞争 + UB。
- `interprocess` 的命名管道名称 Windows 前缀 `\\.\pipe\`，Unix 为文件路径；名称不要硬编码跨平台。
- `sysinfo` 刷新数据需要显式 `system.refresh_*()`；刚创建的对象指标为空。
- 路径拼接用 `PathBuf::push` / `join`，不要手写 `\` 或 `/`。

## 与其他方案对比

- `std::process::Command` vs shell 字符串：Command 直接传参数，避免命令注入；需要 shell 语法时显式 `cmd /C` / `sh -c`。
- `libc` vs `nix`：`libc` 是原始 FFI 绑定，灵活但 unsafe；`nix` 提供安全封装，优先选 `nix`。
- `notify` vs 轮询：事件驱动低延迟但可能丢事件；轮询可靠但耗 CPU。
- `interprocess` vs 网络 socket：本机 IPC 用管道/共享内存；跨主机用 TCP/HTTP（见 [网络 crate](crates-network.md)）。
- Windows 平台深入见 [Windows 开发](windows-development.md)；平台条件编译见 [跨平台](cross-platform.md)。

## 官方文档

- https://doc.rust-lang.org/std/process/struct.Command.html / https://doc.rust-lang.org/std/env/index.html
- https://docs.rs/libc / https://docs.rs/nix / https://docs.rs/sysinfo / https://docs.rs/which
- https://docs.rs/dirs / https://docs.rs/fs_extra / https://docs.rs/memmap2 / https://docs.rs/interprocess / https://docs.rs/notify
- 相关：[跨平台开发](cross-platform.md)、[FFI](ffi.md)、[Unsafe 与底层](unsafe-low-level.md)
