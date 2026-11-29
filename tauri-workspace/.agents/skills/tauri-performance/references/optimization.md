# 性能优化细节

## 一、建立基线

优化前记录：

```text
启动时间：main() → 主窗口首次可交互
包体积：安装包与解压后大小
内存：空闲 / 打开典型页面 / 导入 10k 行
关键操作：列表加载、搜索、导入、导出
```

前端打点：

```ts
performance.mark("app-start");
// 首屏渲染后
performance.mark("app-ready");
performance.measure("startup", "app-start", "app-ready");
```

Rust 打点：

```rust
let start = std::time::Instant::now();
// 初始化
tracing::info!(elapsed_ms = start.elapsed().as_millis(), "db init done");
```

## 二、启动优化

### 按需初始化

```rust
#[derive(Default)]
pub struct LazyBackend {
    pool: tokio::sync::OnceCell<sqlx::SqlitePool>,
}

impl LazyBackend {
    pub async fn pool(&self, app: &tauri::AppHandle) -> Result<&sqlx::SqlitePool, String> {
        self.pool
            .get_or_try_init(|| async { crate::db::open(app).await })
            .await
            .map_err(|e| e.to_string())
    }
}
```

适合首次打开某页面才需要数据库的场景；代价是首次操作变慢。

### 骨架屏 + 事件

```rust
.setup(|app| {
    let handle = app.handle().clone();
    tauri::async_runtime::spawn(async move {
        match crate::backend::init(&handle).await {
            Ok(()) => { let _ = handle.emit("backend-ready", ()); }
            Err(err) => { let _ = handle.emit("backend-error", err.to_string()); }
        }
    });
    Ok(())
})
```

前端先显示加载态，收到 `backend-ready` 后再拉数据。

### 窗口

- `visible: false` + 前端 `show()`。
- 不要启动时创建全部窗口；按需 `WebviewWindowBuilder`。
- 不需要的窗口用 `close()` 销毁，而不是长期隐藏。

## 三、Rust 编译与体积

```toml
[profile.release]
codegen-units = 1
lto = true
opt-level = "s"
panic = "abort"
strip = true
```

注意事项：

- `panic = "abort"` 会让 `catch_unwind` 失效，也会影响某些测试；确认依赖没有依赖 unwind。
- `strip = true` 会移除符号；需要崩溃报告时保留 debug 符号到独立文件。
- 编译时间会明显增加；CI 可以缓存 `target`。

依赖裁剪：

- 用 `cargo tree` 查看重复依赖。
- 关闭不需要的 feature（例如 HTTP client 的默认 TLS 只保留一种）。
- 用 `cargo bloat --release --crates` 找体积大的 crate（需安装）。
- 避免同时引入 `openssl`、`rustls`、`native-tls`。

## 四、前端构建

### 代码分割

```ts
const Settings = () => import("@/views/SettingsView.vue");
```

```ts
// 路由懒加载
{ path: "/settings", component: () => import("@/views/SettingsView.vue") }
```

### 手动分包

```ts
build: {
  rollupOptions: {
    output: {
      manualChunks(id) {
        if (id.includes("node_modules")) {
          if (id.includes("element-plus")) return "element-plus";
          if (id.includes("echarts")) return "echarts";
          return "vendor";
        }
      },
    },
  },
}
```

把大库拆出首屏 chunk，避免"一个 2MB 的 vendor.js"。

### 按需引入

```ts
// 只引入用到的 ECharts 模块
import * as echarts from "echarts/core";
import { LineChart } from "echarts/charts";
import { GridComponent, TooltipComponent } from "echarts/components";
import { CanvasRenderer } from "echarts/renderers";

echarts.use([LineChart, GridComponent, TooltipComponent, CanvasRenderer]);
```

Element Plus 按需引入见 `../../tauri-frontend/references/ui-styling.md`。

## 五、WebView 渲染

- 长列表虚拟滚动：

```ts
import { useVirtualizer } from "@tanstack/vue-virtual";
```

- 避免在一个渲染周期内修改大量响应式数据；批量更新。
- 表格分页或虚拟化；不要一次渲染 10k 行 DOM。
- 图片使用 `loading="lazy"`、合适的尺寸与格式。
- 减少 `box-shadow`、`filter: blur()` 的大面积使用。
- 动画使用 `transform` / `opacity`，避免触发布局。

## 六、IPC 优化

### 批量

```rust
#[tauri::command]
async fn import_notes(items: Vec<CreateNoteInput>) -> Result<usize, AppError> {
    // 一次事务写入
}
```

### 分页

```ts
const page = await invoke<Page<NoteDto>>("list_notes", { offset, limit: 50 });
```

### 大二进制

不要：

```rust
Vec<u8> // 序列化成 number[]，体积膨胀且慢
```

改用：

- 写入文件，返回路径。
- 或使用 `tauri::ipc::Response` 返回原始字节（前端以 ArrayBuffer 接收，按版本支持）。

### 事件节流

进度事件按时间或百分比节流；不要每个文件/每行发一次。

## 七、数据库优化

```sql
EXPLAIN QUERY PLAN
SELECT id, title FROM notes WHERE title LIKE ? ORDER BY updated_at DESC LIMIT 50;
```

- `LIKE '%kw%'` 无法使用普通索引；大文本搜索考虑 FTS5。
- 排序列建索引。
- 分页避免大 OFFSET；用游标（`WHERE updated_at < ?`）。
- 批量写入用事务。
- 大字段单独存表或文件。

SQLite FTS5 示例：

```sql
CREATE VIRTUAL TABLE notes_fts USING fts5(title, content, content='notes', content_rowid='rowid');
```

需要同步触发器或手动维护索引。

## 八、内存

- 大图片解码后占用内存远大于文件大小；及时释放。
- 缓存要有上限（LRU），不要无限增长。
- 多窗口 WebView 各自占用内存；关闭不用的窗口。
- Rust 端全局缓存用 `DashMap`/`Mutex<HashMap>` 时设置淘汰策略。
- 长时间运行的任务要避免累积日志字符串。

## 九、CPU

- 后台轮询改为事件驱动；必须轮询时降低频率。
- 文件监听加去抖（notify + 时间窗）。
- 压缩/哈希/图像处理放阻塞线程池。
- 避免在渲染线程做重计算；前端用 Worker 处理大计算。

## 十、网络

- 复用 `reqwest::Client`，不要每次请求新建。
- 设置超时与重试上限。
- 大文件下载流式写入磁盘，不要全部读入内存。
- 并发下载限制数量，避免耗尽连接与内存。

## 十一、优化验证

每项优化后重复基线测试，并记录：

```text
优化项：
改动文件：
基线值 → 优化后：
是否引入回归：
备注：
```

没有数据支撑的"优化"可能只是把瓶颈移到别处。
