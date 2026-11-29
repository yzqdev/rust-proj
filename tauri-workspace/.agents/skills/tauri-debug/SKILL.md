---
name: tauri-debug
description: Tauri 2 调试、测试与问题排查：Rust 日志与 tracing、WebView 开发者工具、IPC/权限问题定位、cargo test、tauri::test、Vitest、Vue/React 组件测试与打包后验证。当需要写测试、排查白屏/命令失败/权限错误/仅 Release 复现的问题时使用。
---

# 调试与测试

## Overview

Tauri 问题通常分布在四层：前端、IPC、Rust、系统/打包。有效排查的关键是**先确定问题在哪一层**，再深入；不要一上来就改代码或重装依赖。

```text
前端报错？ → WebView 控制台
命令没执行？ → 命令注册 / 参数 / 权限
Rust 报错？ → 终端日志 / tracing
只有打包后有问题？ → 资源路径 / CSP / Release 编译
只有某平台有问题？ → WebView / 系统依赖 / 签名
```

## 调试流程

1. **稳定复现**：记录操作步骤、期望结果、实际结果、环境（`pnpm tauri info`）。
2. **看第一处错误**：完整日志的第一段通常比最后一行更有价值。
3. **分层定位**：前端 Console → IPC 参数 → Rust 日志 → 系统事件。
4. **最小复现**：去掉无关插件、窗口、页面，保留能复现的最小代码。
5. **验证修复**：不只验证现象消失，还要确认没有引入新问题。

## Rust 日志

```rust
// lib.rs 或 main.rs 启动处
tracing_subscriber::fmt()
    .with_env_filter(
        tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "info,my_app=debug".into()),
    )
    .init();
```

```powershell
$env:RUST_LOG="debug"; pnpm tauri dev
```

```rust
tracing::debug!(path = %path, "reading file");
tracing::error!(?err, "import failed");
```

需要用户侧日志文件时用 `tauri-plugin-log`：

```rust
tauri::Builder::default()
    .plugin(tauri_plugin_log::Builder::new().build())
```

前端：

```ts
import { attachConsole } from "@tauri-apps/plugin-log";
await attachConsole();
```

## WebView 开发者工具

- 调试构建通常可右键"检查"打开 DevTools。
- 也可以通过 Rust 主动打开：

```rust
#[cfg(debug_assertions)]
if let Some(window) = app.get_webview_window("main") {
    window.open_devtools();
}
```

- Windows 可用 WebView2 远程调试：

```powershell
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS="--remote-debugging-port=9222"
pnpm tauri dev
```

然后用浏览器访问 `http://localhost:9222`。

- macOS 可在 Safari 的"开发"菜单中检查 WKWebView；Linux 使用 WebKit Inspector（按环境支持）。

## IPC 调试

在 API 层统一记录：

```ts
export async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const started = performance.now();
  try {
    const result = await invoke<T>(cmd, args);
    console.debug(`[ipc] ${cmd} ok ${Math.round(performance.now() - started)}ms`);
    return result;
  } catch (error) {
    console.error(`[ipc] ${cmd} failed`, { args, error });
    throw error;
  }
}
```

Rust 侧：

```rust
#[tauri::command]
async fn create_note(input: CreateNoteInput) -> Result<NoteDto, AppError> {
    tracing::debug!(?input, "create_note");
    // ...
}
```

检查清单：

- 命令是否注册（`generate_handler!`）？
- 前端参数名是否 camelCase？
- 结构体是否 `rename_all`？
- 返回值是否可序列化？
- 是否被权限拦截？
- 是否只在某个窗口失败（label 不匹配）？

## 权限问题定位

1. 记录完整错误文本。
2. 在 `src-tauri/gen/schemas/desktop-schema.json` 搜索命令或权限。
3. 检查 capability 的 `windows` 是否包含当前 label。
4. 检查 `permissions` 是否包含该标识符。
5. 检查 scope 是否覆盖路径/URL。
6. 重新构建（权限 schema 与配置在构建时处理）。

## 仅 Release 复现的问题

常见原因：

| 现象 | 原因 | 排查 |
|---|---|---|
| 白屏 | `frontendDist`、路由 base、CSP | 用 `tauri build --debug` 对比 |
| 资源 404 | 动态路径、public 资源、大小写 | 检查产物与引用路径 |
| 命令失败 | 调试代码被 `cfg(debug_assertions)` 排除 | 检查条件编译 |
| 性能问题 | Release 优化/日志差异 | 用 profiling 对比 |
| 插件失效 | 权限/配置只在开发生效 | 检查生产配置与构建日志 |

`pnpm tauri build --debug` 可以在保留调试信息的同时走打包流程，是定位"仅 Release"问题的常用手段。

## Rust 测试

### 单元测试

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_title() {
        let input = CreateNoteInput { title: "  ".into(), content: String::new() };
        assert!(validate(&input).is_err());
    }
}
```

### 异步测试

```rust
#[tokio::test]
async fn creates_note() {
    let pool = sqlx::SqlitePool::connect("sqlite::memory:").await.unwrap();
    sqlx::query("CREATE TABLE notes (id TEXT PRIMARY KEY, title TEXT NOT NULL)")
        .execute(&pool)
        .await
        .unwrap();

    // 调用 service 并断言
}
```

### 命令测试

优先把逻辑放 service，命令只做转换；这样大部分测试不需要 Tauri 运行时。需要测试命令本身时，使用 Tauri 的 `test` feature 与 mock runtime（API 细节以当前版本文档为准）：

```toml
[dev-dependencies]
tauri = { version = "2", features = ["test"] }
```

```rust
#[cfg(test)]
mod tests {
    use tauri::test::{mock_builder, mock_context, noop_assets};

    #[test]
    fn greet_command_works() {
        let app = mock_builder()
            .invoke_handler(tauri::generate_handler![greet])
            .build(mock_context(noop_assets()))
            .unwrap();

        // 通过 IPC 测试工具调用命令并断言
        let _ = app;
    }
}
```

`mock_context`、`noop_assets`、IPC 测试辅助函数的签名可能随版本变化；使用前查 `tauri::test` 文档。

## 前端测试

### Vitest

```ts
// vite.config.ts 或 vitest.config.ts
import { defineConfig } from "vitest/config";

export default defineConfig({
  test: {
    environment: "jsdom",
    setupFiles: ["./src/test/setup.ts"],
  },
});
```

### Mock Tauri API

```ts
// src/test/setup.ts
import { vi } from "vitest";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(async (cmd: string) => {
    if (cmd === "list_notes") return [];
    throw new Error(`unexpected command: ${cmd}`);
  }),
}));
```

### Vue / React 组件测试

```ts
// Vue
import { mount } from "@vue/test-utils";
const wrapper = mount(NoteList, { props: { notes: [] } });
expect(wrapper.text()).toContain("暂无数据");
```

```tsx
// React
import { render, screen } from "@testing-library/react";
render(<NoteList notes={[]} />);
expect(screen.getByText("暂无数据")).toBeTruthy();
```

## 打包后验证

1. `pnpm tauri build --debug` 确认打包产物可运行。
2. 在干净用户环境安装，检查数据目录、权限、通知。
3. 验证卸载是否清理注册表/文件关联。
4. 跨平台在目标系统验证，不只看 Windows。
5. 自动更新：用旧版本安装包升级到新版本，确认签名与版本号。

## 测试策略建议

| 层级 | 工具 | 覆盖 |
|---|---|---|
| Rust 业务逻辑 | `cargo test` | service、repository、错误分支 |
| 命令边界 | `tauri::test` 或提取纯函数 | 参数转换、错误映射 |
| 前端组件 | Vitest + Vue Test Utils / RTL | 渲染、交互、空态 |
| IPC 集成 | 启动应用的最小脚本 | 关键命令端到端 |
| 安装包 | 手动/CI 安装验证 | 安装、启动、卸载 |

不把 Playwright 作为默认测试方案；桌面应用优先 Rust 测试与组件测试，必要时再引入端到端工具。

## References

- 详细测试与调试示例：`references/testing-and-debugging.md`
- 常见问题索引：`../../docs/troubleshooting.md`
- Rust 测试基础：`F:\rust-proj\rust-workspace\.agents\docs\testing.md`
