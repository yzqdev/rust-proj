# 多媒体处理（图像、音频、视频、OpenCV）

## 概念与用途

- 图像：`image` crate 负责解码/编码/基础变换（缩放、裁剪、像素访问）。
- 视频：`ffmpeg-next` 是 FFmpeg 的 Rust 绑定；依赖本机 FFmpeg 开发库（Windows 上系统库路径/版本匹配是主要难点）。
- 音频播放：`rodio`（高级播放）、`cpal`（底层音频设备 I/O）。
- 音频解码：`symphonia`（纯 Rust 解码器集合，适合无需 FFmpeg 的场景）。
- 计算机视觉：`opencv` crate（需本机 OpenCV 与绑定生成）。
- 像素缓冲：`pixels` 提供简化像素缓冲区 + wgpu 渲染（常用于模拟器/像素艺术）。

## 核心 API/配置

- `image::{open, DynamicImage, GenericImageView}`；`img.resize_exact(w, h, FilterType::Lanczos3)`；`img.to_rgba8()` 得到原始像素。
- `rodio::{OutputStream, play_once}`；`OutputStream::try_default()?` 获取设备流。
- `cpal::traits::{DeviceTrait, HostTrait}`；`host.default_output_device()` → `device.build_output_stream(...)`。
- `symphonia::core::codecs::Decoder` + `FormatReader`；需按媒体探测格式。
- `ffmpeg-next::format::input` / `codec::Context`；API 与 FFmpeg 版本耦合，文档标注的版本必须匹配本机库。
- `opencv` 的 build script 会查找 OpenCV 安装；Windows 环境变量 `OPENCV_DIR` 可能需要设置（待核实当前 crate 要求）。

## Cargo.toml 依赖片段

```toml
[dependencies]
image = "0.25"
rodio = "0.20"
cpal = "0.15"
symphonia = { version = "0.5", features = ["mp3", "wav", "aac"] }
# ffmpeg-next = "7"     # 必须与本机 FFmpeg 主版本匹配
# opencv = "0.93"       # 需本机 OpenCV
# pixels = "0.15"
```

## 可运行示例（中文注释）

```rust
use image::{GenericImageView, ImageError};

fn process(path: &str, out: &str) -> Result<(), ImageError> {
    let img = image::open(path)?;                 // 自动识别格式
    println!("原图尺寸: {:?}", img.dimensions());
    let small = img.resize_exact(320, 240, image::imageops::FilterType::Lanczos3);
    small.save(out)?;                             // 按扩展名选择编码器
    Ok(())
}

fn main() {
    if let Err(e) = process("input.png", "output.png") {
        eprintln!("图像处理失败: {e}");
    }

    // 音频播放：保持 OutputStream 存活直到播放结束
    let Ok((_stream, handle)) = rodio::OutputStream::try_default() else {
        eprintln!("无可用音频设备");
        return;
    };
    // 生产代码用 File::open 读取音频文件后调用 play_once
    let _ = handle;
}
```

## 常见坑与修复

- `image` 的 `open` 根据扩展名/内容猜格式；未知格式需显式 `load_from_memory_with_format`。
- `image` 0.25 的 `imageops::FilterType` 与旧版枚举名不同；按 docs.rs 当前版本调整。
- `rodio` 的 `_stream` 必须保持存活，提前 drop 会停止播放；示例中以下划线绑定但仍保留到函数末尾。
- `cpal` 回调运行在实时音频线程：禁止分配/加锁/阻塞；提前准备数据，回调中仅拷贝。
- `ffmpeg-next` 版本与系统 FFmpeg 主版本必须一致；Windows 上 DLL 找不到时检查 PATH 与 MSVC/MinGW ABI 匹配。
- `symphonia` 默认不含所有编解码器；需按格式开启 feature，否则运行时返回“unsupported codec”。
- `opencv` build script 找不到库时先确认本机安装与环境变量，不要假设与 Python OpenCV 相同。
- 大图处理注意内存：`DynamicImage` 解码后为未压缩像素，4K RGBA 约 33 MB。

## 与其他方案对比

- `image` vs `ffmpeg-next`：前者静态图像简单高效；后者视频/容器/编解码全功能但部署复杂。
- `rodio` vs `cpal`：前者开箱播放；后者低延迟、自定义处理（如实时 DSP）。
- `symphonia` vs FFmpeg：前者纯 Rust、易分发；后者格式覆盖广、硬件加速支持更好。
- `opencv` vs `image` + 自写算法：前者算法全但依赖重；后者轻量但功能有限。
- GPU 像素处理见 [图形与游戏](graphics-games.md)；性能分析见 [性能剖析](performance-profiling.md)。

## 官方文档

- https://docs.rs/image / https://docs.rs/rodio / https://docs.rs/cpal / https://docs.rs/symphonia
- https://github.com/zmwangx/rust-ffmpeg / https://docs.rs/ffmpeg-next
- https://github.com/twistedfall/opencv-rust / https://docs.rs/pixels
- 相关：[图形与游戏](graphics-games.md)、[跨平台开发](cross-platform.md)、[性能优化](performance-optimization.md)
