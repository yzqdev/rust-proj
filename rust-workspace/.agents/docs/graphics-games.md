# 图形与游戏开发（Bevy / wgpu / 物理引擎）

## 概念与用途

- 引擎：Bevy（ECS 数据驱动）、Fyrox（场景编辑器 + 引擎）、macroquad（轻量 2D）、ggez（2D 游戏框架）、Godot GDExtension（Rust 写 Godot 扩展）。
- 物理：rapier（2D/3D，维护状态以仓库为准）、avian（Bevy 生态物理，待核实版本）。
- 底层：wgpu（跨平台 GPU API，Vulkan/Metal/DX12/WebGPU）、winit（窗口/事件）、glow（OpenGL）、vulkano / ash（Vulkan 绑定）、glam / nalgebra（数学库）。
- ECS：Bevy 核心是 Entity-Component-System；适合大量实体与解耦系统，学习曲线在概念而非 API。

## 核心 API/配置

- Bevy：`App::new().add_plugins(DefaultPlugins).add_systems(Startup, setup).add_systems(Update, move_system).run()`。
- 组件用 `#[derive(Component)]`，资源用 `#[derive(Resource)]`；系统通过 `Query<&mut Transform>` 访问组件。
- wgpu：`Instance::default()` → `request_adapter` → `request_device` → surface/queue/pipeline；管线创建是主要样板代码。
- `glam::Vec3` / `Mat4` 适合游戏数学；`nalgebra` 更通用（线性代数/自动控制）。
- Godot GDExtension：用 `godot` crate 注册类，需 Godot 4.x 对应版本与扩展配置（待核实具体版本组合）。

## Cargo.toml 依赖片段

```toml
[dependencies]
bevy = "0.16"          # 以 docs.rs / bevyengine.org 为准
# fyrox = "0.38"
# macroquad = "0.4"
# ggez = "0.10"
# rapier2d = "0.17" / rapier3d = "0.17"
# wgpu = "0.20"; winit = "0.30"; glow = "0.16"
# glam = "0.29"; nalgebra = "0.33"
# godot = "0.2"        # Godot 4 GDExtension
```

## 可运行示例（Bevy，中文注释）

```rust
use bevy::prelude::*;

#[derive(Component)]
struct Player;

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn((
        Sprite {
            color: Color::srgb(0.2, 0.8, 0.4),
            custom_size: Some(Vec2::new(60.0, 60.0)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 0.0),
        Player,
    ));
}

// 每帧根据键盘输入移动玩家；DeltaTime 保证与帧率无关
fn move_player(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<&mut Transform, With<Player>>,
) {
    let mut dir = Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW) { dir.y += 1.0; }
    if keys.pressed(KeyCode::KeyS) { dir.y -= 1.0; }
    if keys.pressed(KeyCode::KeyA) { dir.x -= 1.0; }
    if keys.pressed(KeyCode::KeyD) { dir.x += 1.0; }
    if dir == Vec3::ZERO { return; }
    for mut transform in &mut query {
        transform.translation += dir.normalize() * 200.0 * time.delta_secs();
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, move_player)
        .run();
}
```

> Bevy 0.14+ 使用 `Color::srgb` 与 `Time::delta_secs`；旧教程中的 `Color::rgb` / `time.delta_seconds()` 已过时，以当前 docs.rs 为准.

## 常见坑与修复

- Bevy 版本间 API 变化频繁：`Sprite` 结构字段、`Time` 方法名、相机 `Camera2d` 签名都可能不同；锁定版本后按对应文档写代码。
- 系统参数冲突：同一系统中同时 `Query<&mut T>` 和 `Query<&T>` 访问同一组件会运行时 panic；合并成一个 Query 或用 `ParamSet`。
- `DeltaTime` 未使用导致不同帧率下速度不一致；乘以 `time.delta_secs()`。
- wgpu 在 Windows 需正确的 adapter/backend；Debug 构建开启 validation layer 排查管线错误。
- `glow`/OpenGL 驱动差异大；优先 wgpu 做新项目。
- Godot GDExtension 的 Rust 绑定版本必须与 Godot 引擎小版本匹配，否则扩展加载失败。
- 物理引擎与 ECS 的 transform 同步需要专用插件/系统，不要直接手写双向同步。

## 与其他方案对比

| 方案 | 优势 | 代价 |
|---|---|---|
| Bevy | ECS + 插件生态 | 版本迭代快 |
| Fyrox | 编辑器/场景工作流 | 生态较小 |
| macroquad/ggez | 简单 2D | 无 ECS/编辑器 |
| Godot + Rust | 复用 Godot 工具链 | 绑定版本耦合 |
| wgpu/winit | 完全掌控渲染 | 样板代码多 |

- 桌面 UI 见 [桌面开发](desktop.md)；GPU/Web 端见 [WASM](wasm.md)；性能分析见 [性能剖析](performance-profiling.md)。

## 官方文档

- https://bevyengine.org/learn/ / https://docs.rs/bevy
- https://fyrox.rs/ / https://docs.rs/macroquad / https://docs.rs/ggez / https://godot-rust.github.io/
- https://docs.rs/wgpu / https://docs.rs/winit / https://docs.rs/glam / https://docs.rs/nalgebra
- 相关：[桌面开发](desktop.md)、[性能优化](performance-optimization.md)、[Unsafe 与底层](unsafe-low-level.md)
