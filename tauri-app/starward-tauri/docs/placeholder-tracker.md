# Placeholder 追踪表

> 规则：Placeholder 必须保留原版页面结构、入口、交互和模拟数据；页面内明确标注未实现；不得用单一 Coming Soon 页面替代。
> 完成真实功能后从表移除或改为「已实现」。

| 功能 | 原版实现 | 当前状态 | 缺失原因 | 后续实现方案 |
|---|---|---|---|---|
| 游戏安装/更新/修复/卸载 | `GameInstallService` + `Starward.RPC` gRPC named pipe + Sophon 清单 | Placeholder | 需要还原官方下载/补丁/校验协议、Zstd、硬链接、限流 | Rust 独立下载服务；先实现任务列表/进度/暂停交互，再逐步接入真实清单 |
| 预下载 | `PreDownloadService` / `PreDownloadDialog` | Placeholder | 同上 | 复用安装引擎 |
| 更新器 | `UpdateService` / `UpdateWindow` | Placeholder | release manifest / HPatch / zstd / 签名安装 | Rust HTTP + patch crate，独立更新流程 |
| 安装器/卸载器 | `Starward.Setup` / `Setup.Core` | Placeholder | 发布期工具，不属于主 GUI 首版 | 后续独立 crate 或 NSIS 脚本 |
| 公告 WebView 窗口 | `GameNoticeWindow` | Placeholder | WebView2 DOM 注入与 JS 桥与 Tauri 安全边界不同 | 用独立 WebviewWindow 加载可信 URL，改用 Tauri IPC 注入 |
| 游戏账号切换 | `GameAccountSwitcher` | Placeholder | Windows 凭据/注册表 blobs 与官方 token 流程 | Rust + Windows Credential Manager/DPAPI + API 刷新 |
| 登录与 Cookie 管理 | `LoginPage` / `GameRecordPage` / `BBSWebBridge` | Placeholder | 原版 Cookie 明文存 DB，新项目禁止照搬；WebView JS 桥高风险 | Windows 安全存储或 DPAPI；受限 WebviewWindow + OAuth式流程 |
| HoYoLAB / Hyperion 游戏记录 API | `GameRecordService` 1433 行 | Placeholder | 外部接口、动态签名、限流和字段复杂 | 前端保留 14 子页结构与缓存数据，Rust 服务逐项对接 |
| BattleChronicle 外部数据 | `BattleChronicleWindow` | Placeholder | 同上 | 独立窗口 + Rust API service |
| 每日便签 | `DailyNoteButton` | Placeholder | API + 缓存 | Rust 定时缓存 + 前端组件 |
| 抽卡链接获取与同步 | `GachaLogService` 及子类 | Placeholder | 官方接口与 URL 捕获流程 | Rust HTTP service + 前端链接输入/导入 |
| UIGF v3/v4 导入导出 | `Features/Gacha/UIGF/` | Placeholder | JSON 格式和跨游戏映射复杂 | Rust serde 模型 + 前端归档窗口 |
| 云游戏抽卡 | `CloudGameGachaWindow` | Placeholder | 云游戏进程与 WebView2 链接提取 | 保留窗口，后续 Tauri webview 监听 |
| ZZZ 角色池信息抓取 | `ZZZGachaInfoWindow` | Placeholder | WebView2 响应拦截和多语言爬取 | Rust HTTP client/解析器 |
| 游戏内覆盖层 | `OverlayWindow` / `RunningGameService` | Placeholder | WinEvent hook + 窗口定位 | windows crate + 全局事件，需安全评估 |
| 截图捕获 | `ScreenCaptureService` | Placeholder | Windows.Graphics.Capture + D3D11 + Win2D + HDR | windows-rs Graphics.Capture 或辅助 DLL；保留全局热键 UI 与测试按钮 |
| 图片批量转换 | `ImageBatchConvertWindow` | Placeholder | AVIF/JXL/XMP/Win2D/Codec/exe | Rust image codecs + 后台任务 |
| 全局热键 | `HotkeyManager` | Placeholder | RegisterHotKey + 冲突检测 | windows crate RegisterHotKey，事件发到前端 |
| 手柄控制 | `GamepadController` | Placeholder | GameInput SDK + 模拟输入 | windows crate GameInput 或专用 DLL/插件 |
| URL 协议注册与处理 | `UrlProtocolService` | Placeholder | HKCU 注册表 + 命令行动词 | Rust 注册表写入（用户确认）+ CLI 参数解析 |
| 日志上传 | `LogUploadService` | Placeholder | 隐私与服务端端点未确认 | 不在首版实现；保留设置入口说明 |
| 系统托盘 | `SystemTrayWindow` | Placeholder | Tauri Tray 插件尚未接入 | 添加 `tauri-plugin-tray` 或 Rust tray 实现 |
| 视频背景/VP9/HDR 取色 | `AppBackground` / `AccentColorHelper` | Placeholder | 视频编解码、Win2D、取色 | CSS 视频背景 + Rust 取色，后续增强 |
| Genshin HDR 亮度 | `GenshinHDRLuminanceSettingDialog` | Placeholder | 需确认注册表路径和值 | windows crate 注册表读写 |
| 启动鉴权票据 | `GameAuthLoginService` | Placeholder | stoken/mid 与 device fingerprint | 安全存储 + API 刷新 |
| 第三方启动器/CMD 启动 | `GameLauncherService` | Placeholder | 外部 exe 路径和参数 | Rust Command 封装，须校验路径 |
| RPC 后台服务与限速 | `Starward.RPC` / `AdvancedSetting` | Placeholder | named pipe/gRPC | Rust HTTP/named pipe 服务，按功能分阶段实现 |
| 设备 ID / Session ID | `AppConfig.Common` | Placeholder | BIOS/MachineGuid/主机名 hash，UUIDv7 | windows crate/WMI + UUID crate，隐私提示 |
| 便携模式 / 可移动盘路径 | `AppConfig.Configuration.cs` | Placeholder | 安装模式与权限检测复杂 | Rust 启动探测 + 配置路径策略 |

## 已实现真实功能

| 功能 | Rust 命令 | 前端位置 | 验证 |
|---|---|---|---|
| 独立 SQLite 初始化与迁移 | `Database::open/migrate`（内部） | 应用启动时 `AppState::new` | `cargo check` / Tauri build |
| 游戏目录 seed 与列表 | `list_games` | Pinia `useAppStore` | `cargo check` / Tauri build |
| 设置读写 | `get_settings` / `set_setting` | SettingsView 通用开关 | `pnpm build` |
| 独立数据路径 | `get_data_paths` | FileManageSettingView | `pnpm build` |
| 截图目录扫描 | `scan_screenshots` | ScreenshotsView | `pnpm build` |
| 数据库备份 | `backup_database` | FileManageSettingView | `pnpm build` |
| 游戏时长会话记录与列表 | `record_play_session` / `list_play_sessions` | PlayTimeStatsView | `pnpm build` |
| 游戏进程检测 | `check_game_running` | LauncherView 启动状态 | `cargo check` / Tauri build |

真实功能验证状态：编译与打包通过；运行态手工验收未执行。
