# 跨平台开发（cfg / target / 条件依赖 / CI）

## 概念与用途

本机目标 `x86_64-pc-windows-msvc`；已安装 `wasm32-unknown-unknown`。跨平台关注：条件编译、target-specific 依赖、路径/换行/编码差异、静态 vs 动态链接、交叉编译工具链、多平台 CI。平台 API 见 [系统编程](systems-programming.md)、[Windows 开发](windows-development.md)、[WASM](wasm.md)。

## 核心 API/配置

- `#[cfg(target_os = "windows")]` / `#[cfg(unix)]` / `#[cfg(target_arch = "x86_64")]` / `#[cfg(target_family = "wasm")]`；组合用 `all()` / `any()` / `not()`。
- `cfg!(windows)` 是运行期布尔表达式，两侧代码都会类型检查；`#[cfg(...)]` 则完全剔除代码。
- 条件依赖写在 `[target.'cfg(...)'.dependencies]`；Windows 专属 binding 不应出现在全局依赖。
- 交叉编译：`rustup target add <triple>`；链接器由 target 决定（Linux musl 需 musl-gcc/clang，Android 需 NDK，iOS 需 Xcode）。
- 静态链接：`RUSTFLAGS="-C target-feature=+crt-static"`（MSVC 目标常见）；动态库 `crate-type = ["cdylib"]`。
- CI：GitHub Actions matrix 覆盖 Windows/macOS/Linux；缓存 `~/.cargo` 与 `target`，Windows 用 `pwsh` 运行脚本。

## Cargo.toml 依赖片段

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }

[target.'cfg(windows)'.dependencies]
windows-sys = { version = "0.59", features = ["Win32_Foundation", "Win32_System_Threading"] }

[target.'cfg(unix)'.dependencies]
nix = { version = "0.29", features = ["signal"] }

[target.'cfg(target_family = "wasm")'.dependencies]
wasm-bindgen = "0.2"
```

## 可运行示例（中文注释）

```rust
use std::path::PathBuf;

// 编译期分支：平台专属代码完全剔除
#[cfg(windows)]
fn platform_name() -> &'static str { "Windows" }

#[cfg(target_os = "linux")]
fn platform_name() -> &'static str { "Linux" }

#[cfg(target_os = "macos")]
fn platform_name() -> &'static str { "macOS" }

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn platform_name() -> &'static str { "其他平台" }

fn config_path(app: &str) -> PathBuf {
    // dirs crate 已处理平台差异；不要手写 HOME/USERPROFILE 判断
    dirs::config_dir().unwrap_or_else(|| PathBuf::from(".")).join(app)
}

fn main() {
    println!("目标平台: {}", platform_name());
    println!("配置路径: {}", config_path("demo").display());

    // cfg! 为运行期布尔值：两侧都需能通过类型检查
    if cfg!(debug_assertions) {
        println!("debug 构建");
    }
}
```

## 常见坑与修复

- `cfg!(windows)` 分支里调用不存在的 Windows API 仍会编译失败；平台 API 用 `#[cfg(windows)]` 函数隔离。
- `windows-sys` 放全局依赖会导致 Linux CI 编译失败；必须放 target-specific 段。
- 路径分隔符与大小写：Windows 文件系统默认大小写不敏感，Linux 敏感；测试资源文件名要一致。
- 换行符：git 自动转换可能导致测试快照不一致；仓库加 `.gitattributes` 固定文本换行。
- 环境变量 `RUSTFLAGS` 修改会触发全量重编译；CI 中谨慎设置。
- 静态 CRT 与动态 CRT 不可在同一进程混用 C++ 运行时；DLL 边界尤其注意。
- Android/iOS 交叉编译需 NDK/Xcode 环境变量；无法在本机 Windows 上直接产出 iOS 二进制（需 macOS 构建机）。
- `wasm32-unknown-unknown` 无 `std::process`/`std::net`；共享代码需抽象接口按 target 实现。

## 与其他方案对比

| 目标 | 工具链 | 注意 |
|---|---|---|
| Windows (MSVC) | `x86_64-pc-windows-msvc` | 需 Visual Studio Build Tools |
| Linux GNU | `x86_64-unknown-linux-gnu` | 链接 glibc 版本兼容 |
| Linux musl | `x86_64-unknown-linux-musl` | 静态部署简单 |
| macOS | `aarch64-apple-darwin` / `x86_64-apple-darwin` | 需 macOS 主机签名 |
| Android | `aarch64-linux-android` | NDK + `cargo-ndk`（待核实） |
| iOS | `aarch64-apple-ios` | Xcode，仅 macOS |
| WASM | `wasm32-unknown-unknown` | 已安装 |

- 构建工具 `cross` 见 [开发效率工具](dev-tools.md)；FFI 构建见 [FFI](ffi.md)。

## 官方文档

- https://doc.rust-lang.org/reference/conditional-compilation.html
- https://doc.rust-lang.org/rustc/platform-support.html / https://rust-lang.github.io/rustup/cross-compilation.html
- https://github.com/cross-rs/cross / https://docs.rs/dirs
- 相关：[工具链](toolchain.md)、[WASM](wasm.md)、[Windows 开发](windows-development.md)
