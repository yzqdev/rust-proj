# 测试与调试细节

## 一、日志初始化

### tracing-subscriber

```rust
pub fn init_tracing() {
    use tracing_subscriber::{fmt, EnvFilter};

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,my_app=debug,tauri=info"));

    fmt().with_env_filter(filter).with_target(true).init();
}
```

在 `run()` 最开始调用。`RUST_LOG` 控制级别：

```powershell
$env:RUST_LOG="my_app=debug,tauri=debug,sqlx=warn"
pnpm tauri dev
```

### tauri-plugin-log

```rust
tauri::Builder::default()
    .plugin(tauri_plugin_log::Builder::new().build())
```

前端接入：

```ts
import { attachConsole, info, error } from "@tauri-apps/plugin-log";

await attachConsole();
info("app started");
```

日志文件位置由插件配置决定；不要记录密码、令牌、完整路径。

## 二、调试前端

### 打开 DevTools

```rust
#[cfg(debug_assertions)]
{
    use tauri::Manager;
    if let Some(window) = app.get_webview_window("main") {
        window.open_devtools();
    }
}
```

`open_devtools` 需要 `devtools` feature（调试构建通常默认启用）；生产构建是否可用取决于 feature 配置。

### WebView2 远程调试（Windows）

```powershell
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS="--remote-debugging-port=9222"
pnpm tauri dev
```

浏览器打开 `http://localhost:9222`，可以查看页面、Console、Network。远程调试端口不要在生产环境开放。

### 前端日志分级

```ts
const log = {
  debug: (...args: unknown[]) => import.meta.env.DEV && console.debug("[app]", ...args),
  info: (...args: unknown[]) => console.info("[app]", ...args),
  error: (...args: unknown[]) => console.error("[app]", ...args),
};
```

## 三、IPC 计时与错误上下文

```ts
export async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const id = crypto.randomUUID().slice(0, 8);
  const start = performance.now();
  console.debug(`[ipc:${id}] -> ${cmd}`, args);
  try {
    const result = await invoke<T>(cmd, args);
    console.debug(`[ipc:${id}] <- ${cmd} ${(performance.now() - start).toFixed(1)}ms`);
    return result;
  } catch (error) {
    console.error(`[ipc:${id}] !! ${cmd}`, error);
    throw error;
  }
}
```

Rust 侧用同一 ID 记录：

```rust
#[tauri::command]
async fn create_note(request_id: String, input: CreateNoteInput) -> Result<NoteDto, AppError> {
    tracing::debug!(request_id, ?input, "create_note start");
    // ...
}
```

前端把 `requestId` 作为普通参数传入，便于串联日志。

## 四、权限问题定位

### 查找权限标识符

```powershell
Select-String -Path src-tauri/gen/schemas/desktop-schema.json -Pattern "read-text-file" -Context 0,2
```

### 检查 capability

```powershell
Get-Content src-tauri/capabilities/default.json
```

确认：

- `windows` 包含失败窗口的 label。
- `permissions` 包含对应标识符。
- scope 的路径/URL 覆盖实际值。
- 修改后已重新构建。

### 常见错误文本

| 错误 | 含义 | 处理 |
|---|---|---|
| `not allowed` | 权限未授予 | 补权限 |
| `forbidden path` | 路径不在 scope | 调整 scope 或路径 |
| `command not found` | 命令未注册 | 检查 `generate_handler!` |
| `invalid args` | 反序列化失败 | 检查 camelCase、类型 |

## 五、Rust 测试

### 测试 service（推荐）

```rust
pub struct TestDb {
    pub pool: sqlx::SqlitePool,
}

pub async fn setup_db() -> TestDb {
    let pool = sqlx::SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();

    sqlx::query(
        "CREATE TABLE notes (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            content TEXT NOT NULL DEFAULT '',
            updated_at INTEGER NOT NULL
        )",
    )
    .execute(&pool)
    .await
    .unwrap();

    TestDb { pool }
}

#[tokio::test]
async fn create_note_rejects_blank_title() {
    let db = setup_db().await;
    let err = create(&db.pool, CreateNoteInput { title: " ".into(), content: "x".into() })
        .await
        .unwrap_err();
    assert!(matches!(err, AppError::Invalid(_)));
}
```

### 测试错误序列化

```rust
#[test]
fn error_serializes_to_string() {
    let err = AppError::Invalid("bad".into());
    let value = serde_json::to_value(&err).unwrap();
    assert!(value.is_string());
}
```

### 测试命令（mock runtime）

```toml
[dev-dependencies]
tauri = { version = "2", features = ["test"] }
```

```rust
#[cfg(test)]
mod tests {
    use tauri::test::{mock_builder, mock_context, noop_assets};

    #[test]
    fn app_builds_with_commands() {
        let _app = mock_builder()
            .invoke_handler(tauri::generate_handler![crate::commands::greet::greet])
            .build(mock_context(noop_assets()))
            .unwrap();
    }
}
```

更完整的 IPC 测试需要构造请求与读取响应；辅助 API 在不同版本可能变化，使用前查 `tauri::test` 文档。业务价值最高的测试通常不在这一层。

### 测试异步与超时

```rust
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn long_task_completes() {
    let result = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        run_task(),
    )
    .await;
    assert!(result.is_ok());
}
```

## 六、前端测试

### Vitest 配置

```ts
// vitest.config.ts
import { defineConfig } from "vitest/config";
import vue from "@vitejs/plugin-vue";

export default defineConfig({
  plugins: [vue()],
  test: {
    environment: "jsdom",
    globals: true,
    setupFiles: ["./src/test/setup.ts"],
  },
});
```

### Mock invoke 与事件

```ts
// src/test/setup.ts
import { vi } from "vitest";

const handlers = new Map<string, (event: { payload: unknown }) => void>();

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(async (cmd: string) => {
    if (cmd === "list_notes") return [];
    throw new Error(`unexpected command: ${cmd}`);
  }),
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn(async (name: string, handler: (event: { payload: unknown }) => void) => {
    handlers.set(name, handler);
    return () => handlers.delete(name);
  }),
  once: vi.fn(),
  emit: vi.fn(),
}));

export function emitMock(name: string, payload: unknown) {
  handlers.get(name)?.({ payload });
}
```

### 组件测试关注点

- 空态、加载态、错误态。
- 用户操作触发正确的 API 调用（用 `vi.mocked(invoke)` 断言参数）。
- 事件监听在卸载时取消。
- 不要测试 Tauri 本身，只测试自己的逻辑。

## 七、仅 Release 复现

```powershell
pnpm tauri build --debug
```

对比：

| 因素 | 调试构建 | 发布构建 |
|---|---|---|
| 前端资源 | dev server | `frontendDist` 静态文件 |
| CSP | devCsp | csp |
| Rust 优化 | 低 | 高（可能暴露 UB/时序问题） |
| `cfg(debug_assertions)` | true | false |
| DevTools | 可用 | 通常不可用 |

排查顺序：先确认资源路径与 CSP，再检查条件编译代码，最后看 Release 优化相关（未定义行为、浮点差异、时序）。

## 八、打包问题

```powershell
pnpm tauri build --no-bundle
```

先确认 Release 编译通过，再排查安装器问题：

- Windows：NSIS/WiX 工具下载、图标、`productName` 合法性。
- macOS：签名、公证、entitlements。
- Linux：依赖包、AppImage FUSE、桌面入口。

构建日志中的第一个 `error` 通常才是根因。

## 九、跨平台调试

| 平台 | 前端调试 | 备注 |
|---|---|---|
| Windows | WebView2 DevTools / 远程调试 | 最方便 |
| macOS | Safari 开发菜单 | 需要启用开发菜单 |
| Linux | WebKit Inspector | 取决于 WebKitGTK 版本与环境变量 |

平台专属问题（托盘不显示、通知不弹、快捷键无效）必须在目标系统验证，Windows 上无法复现。
