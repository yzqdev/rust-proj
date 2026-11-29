---
name: tauri-performance
description: Tauri 2 性能分析与优化：启动速度、Rust 编译与二进制体积、前端资源、WebView 渲染、IPC 开销、内存/CPU、数据库、大文件与后台任务。当应用启动慢、卡顿、内存高、包体大或需要制定性能优化方案时使用。
---

# 性能分析与优化

## Overview

性能工作先测量，再优化。Tauri 应用的瓶颈通常出现在：

1. 启动阶段的同步初始化（数据库、扫描、插件）。
2. 前端包体与首屏渲染。
3. IPC 传输大对象或高频事件。
4. Rust 端阻塞主线程或占用异步 worker。
5. WebView 渲染大量 DOM / 图表。
6. 二进制与资源体积。

不要同时改多项再测；一次只改一个变量，记录前后数据。

## 测量工具

| 目标 | 工具 |
|---|---|
| 启动耗时 | 在 `main` 与前端 `onMounted` 打时间戳；`tracing` span |
| Rust CPU/内存 | `tracing`、`sysinfo`、任务管理器/活动监视器 |
| Rust 火焰图 | `cargo flamegraph`（需安装，Windows 需 perf 替代方案） |
| 前端性能 | WebView DevTools Performance / Network 面板 |
| 包体 | `pnpm build` + 产物分析；`cargo bloat`（可选） |
| 数据库 | `EXPLAIN QUERY PLAN`、SQLx 慢查询日志 |
| 二进制大小 | 比较 `target/release` 产物、`cargo bloat` |

## 启动优化

### 延迟初始化

```rust
.setup(|app| {
    let handle = app.handle().clone();
    tauri::async_runtime::spawn(async move {
        // 数据库迁移、索引构建等耗时任务
        if let Err(err) = init_backend(&handle).await {
            tracing::error!(?err, "backend init failed");
        }
    });
    Ok(())
})
```

前端先显示骨架屏，初始化完成后通过事件通知。

### 窗口显示策略

```json
{ "label": "main", "visible": false }
```

```ts
await getCurrentWindow().show();
```

避免"白屏 → 内容"的闪烁，也让用户感知更快。但不要无限期不显示：初始化失败时要有兜底。

### 减少启动插件

只注册实际使用的插件；数据库连接池、HTTP client 按需创建。插件初始化顺序影响启动，但不建议为了微秒级优化牺牲可维护性。

## Rust 端

### 避免阻塞主线程

- 同步命令默认在主线程；耗时逻辑改为 `async` 命令 + `spawn_blocking`。
- 文件 IO、压缩、图像处理、同步 SQLite 都可能是阻塞源。
- 异步 worker 不要执行 CPU 密集任务，否则会拖慢其他异步命令。

```rust
#[tauri::command]
async fn build_thumbnail(path: String) -> Result<Vec<u8>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        // 图像解码/缩放
        Ok::<_, std::io::Error>(Vec::new())
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}
```

### 减少不必要的 clone

命令参数用 `&str`、`&[T]` 或按需 `String`；大对象在 service 内部用引用传递，最后只 clone 需要返回的部分。Rust 所有权规则见 Rust 工作区。

### 并发与锁

- 全局 `Mutex` 会让所有命令串行；按数据拆分锁。
- 读多写少用 `RwLock`。
- 数据库用连接池，不要用一个连接加锁。

## 前端

### 构建产物

```ts
// vite.config.ts
build: {
  target: "chrome105",
  minify: "esbuild",
  sourcemap: false,
  rollupOptions: {
    output: {
      manualChunks: {
        vendor: ["vue", "vue-router", "pinia"],
      },
    },
  },
}
```

- 生产关闭 sourcemap（除非需要错误追踪，可上传到服务端后不随包分发）。
- 路由懒加载，首屏只加载必要页面。
- UI 库按需引入；图表库只引入用到的 chart 类型。
- 图标按需导入，不要整包引入。

### 渲染

- 长列表用虚拟滚动（TanStack Virtual / Element Plus 虚拟表格）。
- 避免在模板中做重计算，用 `computed` / `useMemo`。
- 大图使用缩略图与懒加载。
- 减少大面积 blur、阴影、持续动画。
- 表格列很多时考虑横向滚动而不是压缩。

### 资源

- 字体、图片随包分发并压缩。
- 不在启动时加载全部图片；按页面懒加载。
- 使用合适的图片格式（WebP/AVIF 需确认 WebView 支持）。

## IPC

| 问题 | 优化 |
|---|---|
| 高频小调用 | 合并为批量命令 |
| 大列表 | 分页、字段裁剪 |
| 大二进制 | 文件路径 / raw response / 分块 |
| 高频进度 | 节流（每 50ms 或每 1%） |
| 重复序列化 | 后端缓存结果，前端按需拉取 |

```rust
// 进度节流示例
let mut last = std::time::Instant::now();
for current in 0..total {
    if last.elapsed() >= std::time::Duration::from_millis(50) || current == total - 1 {
        channel.send(Progress { current, total })?;
        last = std::time::Instant::now();
    }
}
```

## 数据库

- 为查询条件与排序字段建索引。
- 用 `EXPLAIN QUERY PLAN` 确认是否走索引。
- 批量写入用事务。
- 避免 `SELECT *` 取大字段。
- 大文本/二进制放文件，数据库存路径与元数据。
- WAL 模式提升并发；写仍然串行，长事务会阻塞。
- 启动时迁移要快；大表变更分步执行。

## 二进制与安装包

```toml
[profile.release]
codegen-units = 1
lto = true
opt-level = "s"
panic = "abort"
strip = true
```

取舍：

| 配置 | 体积 | 性能 | 注意 |
|---|---|---|---|
| `lto = true` | 更小 | 通常更好 | 编译更慢 |
| `codegen-units = 1` | 更小 | 更好 | 编译更慢 |
| `opt-level = "s"` | 小 | 略低 | 也可用 `"z"` |
| `panic = "abort"` | 小 | — | 不能用 `catch_unwind`，测试/回滚需评估 |
| `strip = true` | 小 | — | 丢失符号，崩溃分析变难 |

还可以：

- 移除不用的 feature（Tauri 与依赖）。
- 用 `cargo bloat` 找出体积大的 crate。
- 避免重复引入多个 HTTP/TLS/图像库。
- 前端资源压缩、删除未使用字体与图标。

## WebView 与窗口

- 窗口越多，WebView 进程/内存越多；不需要时销毁而不只是隐藏。
- 启动时不要预创建所有窗口。
- 透明、无边框、阴影等效果有渲染成本，按需使用。
- 大量并发动画会占用 GPU/CPU；低配设备上要降级。

## 优化检查清单

1. 是否有基线数据（启动时间、内存、包体、关键操作耗时）？
2. 启动时是否同步做了数据库迁移/大文件扫描？
3. 首屏是否加载了不必要的路由/图表/编辑器？
4. 是否存在全局 `Mutex` 导致串行？
5. 是否有高频 IPC 或超大 payload？
6. 是否有未建索引的查询？
7. Release profile 是否开启 LTO/strip？
8. 是否引入了多个功能重叠的大依赖？
9. 优化后是否复测并记录数据？

## References

- 各方向的具体配置与代码：`references/optimization.md`
- 调试与测量：`../tauri-debug/SKILL.md`
- Rust 性能基础：`F:\rust-proj\rust-workspace\.agents\docs\performance-optimization.md`
