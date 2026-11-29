# 常见问题排查索引

本文件按现象归类 Tauri 2 的常见问题。排查顺序统一为：**确认版本 → 看完整日志 → 缩小到最小复现 → 检查配置与权限 → 再改代码**。具体开发流程见 `tauri-debug` Skill。

## 一、开发阶段

### 1. `pnpm tauri dev` 启动后白屏

| 可能原因 | 排查方式 |
|---|---|
| `devUrl` 端口与 Vite 不一致 | 浏览器访问 `devUrl`；检查 `vite.config.ts` 的 `server.port` |
| `beforeDevCommand` 未真正启动服务 | 单独运行 `pnpm dev`，确认无报错 |
| 前端入口报错 | 打开开发者工具（调试构建通常可右键检查）看 Console |
| CSP 拦截脚本/样式 | 看 Console 的 CSP 报错；开发期可临时设置 `app.security.devCsp` 验证 |
| 端口被占用 | Vite 会换端口；`strictPort: true` 可让冲突直接失败，便于发现 |

### 2. 修改 Rust 代码后没有生效

- Tauri CLI 会监听 `src-tauri` 并重新编译；若首次编译很慢，等待编译完成。
- 修改 `tauri.conf.json`、`capabilities`、`build.rs` 后通常需要重启 `tauri dev`。
- 修改插件配置或新增权限后，重新构建才会生成新的 `gen/schemas`。

### 3. Windows 编译报链接错误 / 找不到 `link.exe`

- 确认安装 Visual Studio 的"使用 C++ 的桌面开发"工作负载（本机为 VS Professional 2026）。
- 在"x64 Native Tools Command Prompt"或已配置 MSVC 环境的 pwsh 中运行；或重启终端让环境变量生效。
- 检查 Rust target：`rustup target list --installed` 应包含 `x86_64-pc-windows-msvc`。

### 4. WebView2 相关错误

- 运行时缺失：安装 WebView2 Evergreen Runtime（本机已安装 158.x）。
- 企业环境禁止自动下载：构建时使用 `bundle.windows.webviewInstallMode` 的离线安装模式。
- 窗口空白且无报错：尝试设置 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` 开启远程调试进一步观察。

## 二、IPC 与命令

### 1. `invoke` 报 "command not found" / 命令未注册

- 检查命令是否加入 `tauri::generate_handler![...]`。
- 检查命令名大小写：前端传入的是 Rust 函数名（snake_case 原样）。
- 检查命令是否定义在正确模块并被 `pub` 导出。
- 新增命令后需要重新编译。

### 2. 参数反序列化失败

- Tauri 2 默认按 camelCase 接收参数：Rust `file_path` 对应前端 `filePath`。
- 复杂类型字段需 `#[serde(rename_all = "camelCase")]` 或前端按 Rust 字段名传。
- `Option<T>` 可以不传或传 `null`；非 `Option` 的缺失字段会报错。
- 数字类型越界：`u8`/`u32` 收到负数或过大值会失败。

### 3. 命令返回错误但前端拿不到细节

- 命令返回 `Result<T, E>` 时，`E` 必须实现 `serde::Serialize`。
- 直接返回 `anyhow::Error` 不可序列化；应在边界转换为自定义错误或字符串。
- 前端 `invoke` 的 rejection 是错误值本身，不是 `Error` 实例，注意类型处理。

### 4. 事件收不到

- Rust 端 emit 需要引入 `tauri::Emitter` trait。
- 前端 `listen` 的事件名必须完全一致（区分大小写）。
- 多窗口场景：`app.emit` 广播所有窗口；`emit_to(label, ...)` 只发给指定窗口。
- 组件卸载时记得调用 `unlisten()`，否则可能重复监听或内存泄漏。

## 三、权限与安全

### 1. "not allowed" / "permission denied"

排查顺序：

1. 确认调用的 API 属于哪个插件或 core 模块。
2. 在 `src-tauri/gen/schemas/` 中查找对应权限标识符。
3. 检查 `capabilities/*.json` 的 `windows` 是否包含当前窗口 label。
4. 检查 `permissions` 是否包含该标识符。
5. 检查 scope 是否覆盖目标路径/URL。
6. 修改后重新构建。

### 2. 文件读写被拒绝

- `fs` 插件需要同时满足命令权限与路径作用域。
- 使用 `$APPDATA`、`$APPCONFIG` 等变量而不是硬编码绝对路径。
- 用户通过 `dialog` 选择的路径不会自动获得 fs 权限，仍需 scope 覆盖（或使用 dialog 插件返回的路径配合允许范围）。

### 3. 远程页面调用 API 失败

- 默认只有本地内容拥有 capability 权限。
- 需要 `remote.urls` 显式声明允许的远程来源；不要为了方便放开任意 URL。

### 4. CSP 报错

- 控制台出现 `Refused to load ...` / `Refused to connect ...`。
- 检查 `app.security.csp` 的 `script-src`、`style-src`、`img-src`、`connect-src`。
- Tauri 需要 `ipc:` 与 `http://ipc.localhost` 等内部协议；不要手动删掉 Tauri 注入的部分。
- 本地资源协议需要 `asset:` / `http://asset.localhost`，并开启 `assetProtocol`。

## 四、窗口与桌面集成

### 1. 多窗口 API 报错

- 每个窗口必须有唯一 `label`。
- 权限按窗口 label 匹配；新建窗口若未在 capability 中列出，可能没有权限。
- 窗口关闭后再次获取会失败，需要重新创建。

### 2. 无边框窗口无法拖动

- 设置 `decorations: false` 后，需要在前端给可拖动区域加 `data-tauri-drag-region`。
- 按钮等交互元素不要放在拖动区域内，或阻止事件冒泡。

### 3. 托盘图标不显示

- 检查 `Cargo.toml` 是否启用 `tray-icon` feature（按项目配置）。
- 检查图标路径与格式；Windows 推荐 `.ico`。
- 动态创建托盘需要在 `setup` 中完成，并保留 `TrayIcon` 句柄避免被释放。

### 4. 窗口状态不恢复

- `window-state` 插件需要在 Builder 中初始化。
- 多显示器变化后位置可能越界，需要插件或自定义逻辑校正。

## 五、打包与发布

### 1. `tauri build` 失败在打包阶段

- 先用 `pnpm tauri build --no-bundle` 确认 Release 编译通过。
- Windows MSI 需要 WiX，NSIS 需要 NSIS 工具链；首次构建会下载，网络受限时容易失败。
- 检查图标文件是否齐全、`productName` 是否包含非法字符。
- 看完整日志中的第一个错误，不要只看最后一行。

### 2. 打包后白屏，开发模式正常

- 检查 `frontendDist` 是否指向正确产物目录。
- 检查路由模式：history 路由在自定义协议下可能需要调整 base 或改用 hash。
- 检查 CSP 是否阻止了生产环境的资源。
- 检查是否引用了开发服务器地址（如硬编码 `localhost`）。

### 3. 安装包体积过大

- 前端产物是否包含 sourcemap、未压缩资源、整包 UI 库。
- Rust 是否开启 release 优化（`lto`、`strip`、`opt-level`）。
- 是否引入了不必要的大依赖（数据库驱动、图像处理、多个 HTTP 客户端）。

### 4. 自动更新失败

- 检查 `createUpdaterArtifacts`、`plugins.updater.pubkey`、`endpoints`。
- 检查更新产物签名是否由同一私钥生成。
- 检查版本号是否递增（更新器按版本比较）。
- 检查更新服务器返回的 JSON 格式与平台/架构占位符。

## 六、跨平台

| 平台 | 常见问题 | 参考 |
|---|---|---|
| Windows | MSVC 缺失、WebView2 缺失、NSIS/WiX 下载失败 | 本文第一、五节 |
| macOS | 未签名/未公证被 Gatekeeper 拦截、entitlements 缺失 | `tauri-cross-platform` Skill |
| Linux | WebKitGTK 依赖缺失、AppImage 运行库问题、托盘需要 appindicator | `tauri-cross-platform` Skill |

## 七、求助时提供的信息

1. `pnpm tauri info` 输出。
2. `Cargo.toml`、`package.json`、`tauri.conf.json` 相关片段。
3. 完整错误日志的第一段与堆栈，不要只截最后一行。
4. 最小复现步骤：什么操作、期望结果、实际结果。
5. 操作系统版本与 WebView 版本。
