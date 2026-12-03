# inknote 已知坑

## 2026-12-01 Tauri CLI 版本一致性检查阻断打包

- 现象：`pnpm tauri build` 报 `Found version mismatched Tauri packages`，提示 tauri crate 与 @tauri-apps/* npm 包的 major/minor 不一致。
- 原因：本工作区 Rust 侧 Cargo.lock 锁定 tauri 2.12.7，而 `^2.12.0` 的 npm 依赖解析到 2.13.x；dialog/shell 插件同样存在 Rust/npm 版本错配。
- 解决：npm 包版本与 `Cargo.lock` 中 Rust crate 版本对齐：`@tauri-apps/api@2.12.5`、`@tauri-apps/plugin-dialog@2.8.4`、`@tauri-apps/plugin-shell@2.6.0`。注意其他工作区项目可能锁定 2.12.x，不能用最新的 2.13.x npm 包。
- 规避：新建 Tauri 项目时先查 `Cargo.lock` 的实际版本，再固定 npm 版本，不用 `^2` 范围。

## 2026-12-01 Tauri 2.12.x release 构建 open_devtools 缺失

- 现象：`cargo check`（debug）通过，但 `pnpm tauri build`（release）报 `no method named open_devtools found for WebviewWindow`。
- 原因：tauri 2.12.7 的 `open_devtools` 受 `#[cfg(any(debug_assertions, feature = "devtools"))]` 限制，release 构建需要 `devtools` feature。
- 解决：`Cargo.toml` 中 `tauri = { version = "2", features = ["tray-icon", "devtools"] }`。

## 2026-12-01 Vite 8 + pnpm 12 构建脚本拦截

- 现象：Vite 8 build 报 `Cannot find package 'esbuild'`；`pnpm add` 报 `ERR_PNPM_IGNORED_BUILDS`。
- 原因：Vite 8 将 esbuild 改为需显式安装的 peer dependency；pnpm 12 默认拦截依赖构建脚本。
- 解决：在 `package.json` 显式加 `esbuild` devDependency，并在 `pnpm-workspace.yaml` 写 `allowBuilds: { esbuild: true, '@parcel/watcher': true }`（package.json 的 `pnpm.onlyBuiltDependencies` 在 pnpm 12 不生效）。

## 2026-12-01 Vite 8 target safari13 不支持解构转译

- 现象：`vite build` 报 `Transforming destructuring to the configured target environment ("safari13"...) is not supported yet`。
- 原因：模板中的 `safari13` 目标过低，esbuild 不支持将解构转译到该目标。
- 解决：`vite.config.ts` 的非 Windows 目标改为 `es2022`（Windows 保持 chrome105；本机 WebView2 158 支持现代语法）。

### 2026-12-01 Tauri 2 命令参数被前端 undefined 丢弃导致 "missing required key"

- 现象：点击「新建文档」报 `invalid args 'title' for command 'docs_create': missing required key title`。
- 原因：前端 `invoke(cmd, { title: undefined })` 时，Tauri 2 会丢弃值为 `undefined` 的字段；Rust 命令参数 `title: Value` 是必需的，因此报缺失。`null` 不会被丢弃（对应 `Option<T>` = None）。
- 解决：
  1. 前端 `src/api/index.ts` 的 `unwrap()` 统一过滤 `undefined` 参数（保留 `null`）；
  2. Rust `docs_create` 的 `title` 参数改为 `Option<Value>` 兜底。
- 注意：只改前端不够——Release 二进制内嵌前端资源，必须重新执行 `pnpm tauri build` 才会生效；单独 `pnpm build` 只更新 `dist/`，不影响已打包 exe。
- 验证：重建后新建文档成功，SQLite `docs` 表真实写入，重启后数据持久化。
