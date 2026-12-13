# 原版 Starward 功能清单

> 基于 `F:\tools\Starward` 本地源码，2026-12-13。
> 状态定义：`已实现`（新项目）、`部分完成`、`Placeholder`（保留 UI 和交互入口但数据/系统能力未真实接入）、`待实现`。

## 0. 基础事实

- 解决方案 `Starward.slnx` 含 7 项：主 GUI `Starward`（WinUI 3 / net10.0-windows10.0.26100.0）、跨平台 API 层 `Starward.Core`、本地化 `Starward.Language`、C++ 启动器 `Starward.Launcher`、gRPC 安装服务 `Starward.RPC`、安装核心 `Starward.Setup.Core`、安装器 GUI `Starward.Setup`。
- 主 GUI 约 79 个 XAML、30k 行页面 code-behind。原项目没有独立 ViewModel 类；每个 Page/Window/UserControl 自身带 `[ObservableProperty]` / `[RelayCommand]` 充当 VM。
- 数据库 `StarwardDatabase.db` 由 `DatabaseService` 管理，21 个迁移版本；设置存 `Setting(Key,Value)`，游戏记录、抽卡、时长、自查询数据分表保存。
- 图片、字体、编码 DLL 主要在 NuGet `Starward.Assets 0.6.5` / `Starward.Codec` / `Starward.NativeLib` / `Starward.GameInput` / `Starward.Win2D`，源码树没有这些二进制资源。
- 本地化：主应用 `Lang.resx` 883 条 + 12 种语言；Core 70 条；Setup 32 条。

## 1. 主导航与启动器

| 模块 | 页面 | 功能 | 原版实现 | 数据来源 | 交互行为 | 数据保存 | 关联 | Tauri 迁移方案 | 当前状态 | 技术难点 |
|---|---|---|---|---|---|---|---|---|---|---|
| 导航 | MainView | 主导航 7 项：Launcher/GameSetting/Screenshot/GachaLog/GameRecord/SelfQuery/GenshinBeyond | `Features/ViewHost/MainView.xaml:49-139`, `.cs:172-232` | `GameFeatureConfig.SupportedPages` | 按游戏隐藏/显示，Frame 跳转，非启动器页面加深遮罩 | 无 | 各页面 | Vue Router + Pinia 当前游戏状态 | 待实现 | 需要按游戏能力矩阵动态路由 |
| 导航 | GameSelector | 左上游戏图标切换、置顶、双击切换并启动、拖拽排序 | `Features/GameSelector/GameSelector.xaml.cs` | 已配置游戏/HoYoPlay API | 单击/双击/拖动 | `Setting` 中 selected biz / pinned | Launcher | 前端图标栏 + Rust 游戏列表命令 | 待实现 | 游戏图标资源来自 NuGet |
| Launcher | GameLauncherPage | 开始/继续游戏、安装、预下载、更新、暂停/继续/停止、定位安装目录、修复/卸载 | `Features/GameLauncher/GameLauncherPage.xaml.cs:117,555-793` | `GameLauncherService`、`GamePackageService`、`HoYoPlayService` | 点击按钮、轮询进度、弹窗确认、拖放背景 | Settings、KVT 缓存 | 安装引擎、后台服务、时长统计 | Rust 命令：路径检测、进程启动、安装 Placeholder | 待实现 | 官方安装协议和 RPC 下载引擎复杂 |
| Launcher | GameBannerAndPost | 横幅轮播、公告红点、打开公告 WebView 窗口 | `Features/GameLauncher/GameBannerAndPost.xaml.cs:224-323` | `GameNoticeService` | 自动轮播、点击公告 | 缓存 | 通知窗口 | 前端轮播 + Rust 数据命令 | 待实现 | 官方 API、图片缓存 |
| Launcher | Events/Notices/Info | 首页左下透明卡片三 Tab 与公告列表 | 官方截图 + `GameLauncherPage` | 公告缓存 | Tab 切换、点击公告 | 缓存 | 公告窗口 | 前端三 Tab + 本地模拟数据 | 待实现 | 官方 API 变更 |
| Launcher | PlayTimeButton | 显示累计时长，打开统计弹窗 | `Features/PlayTime/PlayTimeButton.xaml.cs` | `KVT playtime_total_{biz}` | 点击弹窗 | KVT/DB | 时长记录 | 前端按钮 + Rust DB 查询 | 待实现 | 时长事件模型 v21 聚合 |
| Launcher | StartGameButton | 启动按钮 + 设置齿轮 | `Features/GameLauncher/StartGameButton.xaml` | 游戏状态 | 点击启动/配置 | Settings | 启动器设置 | 前端按钮 + Rust 命令 | 待实现 | 启动参数/鉴权票据 |
| Launcher | GameLauncherSettingDialog | 4 页 FlipView：路径/音轨/启动行为/第三方工具/背景/网络盘/硬链接 | `GameLauncherSettingDialog.xaml.cs` 1232 行 | Settings、本地目录 | 选择路径、定位、删除、卸载、修复、音量、开关 | Settings | 安装引擎、背景 | 前端多步对话框 + Rust 设置命令 | 待实现 | 功能项多且依赖系统 |
| Launcher | DX12IntroDialog | DX12 首次说明 | `Features/GameLauncher/DX12IntroDialog.xaml` | 设置 | 确认/取消 | Settings | 启动 | 前端对话框 | 待实现 | 无 |
| Launcher | GameNoticeWindow | WebView2 公告窗口，DOM 注入与 JS 桥 | `GameNoticeWindow.xaml.cs:130-265` | 官方公告页 | 10 秒定时器、DOM 注入 | 无 | 首页公告 | Tauri WebviewWindow + 受限外部页面 | Placeholder | 外部页面脚本桥在 Tauri 安全模型下需重写 |
| Launcher | PreDownloadDialog / InstallGameDialog | 安装路径、预下载、磁盘信息、开始安装 | `Features/GameInstall/*.xaml` | 官方包服务 | 路径选择、开始/取消 | Settings | RPC 安装 | Placeholder + Rust 路径/file metadata | Placeholder | 下载/补丁/校验引擎需重写 |

## 2. 游戏安装与更新

| 模块 | 页面 | 功能 | 原版实现 | 数据来源 | 交互行为 | 数据保存 | 关联 | Tauri 迁移方案 | 当前状态 | 技术难点 |
|---|---|---|---|---|---|---|---|---|---|---|
| 安装 | GameInstallService | gRPC 客户端同步任务、安装/更新/修复/卸载、暂停停止、进度流 | `Features/GameInstall/GameInstallService.cs` | `GameInstallerClient` | 由启动器按钮调用 | Settings | RPC | 前端进度 UI + Rust Placeholder 服务 | Placeholder | gRPC named pipe 服务重写成本高 |
| 安装 | RPC Server | Kestrel named pipe、`GameInstall.proto`/`Sophon.proto`、Chunk/CompressedPackage/Patch 下载、Zstd、限流、硬链接、卸载截图备份 | `src/Starward.RPC/` | 官方包清单 | 后台服务 | 文件 | 安装器 | Rust 后台任务/下载服务，后续分阶段替换 | Placeholder | 需要还原官方 CDN/清单协议 |
| 更新 | UpdateService / UpdateWindow | 差分更新、manifest、HPatch、zstd、hash、备份还原、重启 | `Features/Update/UpdateService.cs` 533 行、`UpdateWindow.xaml.cs` 776 行 | GitHub release manifest | 检查、下载、进度、取消、重启 | 缓存、`version.ini` | 设置关于页 | Rust HTTP 下载 + 前端窗口 | Placeholder | 更新器与签名/安装流程 |
| 安装 | Setup / Setup.Core | 独立安装器、卸载器、注册表、快捷方式、URL 协议、7z 自删除 | `src/Starward.Setup*` | 发布包 | 安装/更新/卸载 | 注册表/文件系统 | 发布流水线 | 不纳入首版 GUI，文档记录 | Placeholder | 发布场景独立工具 |

## 3. 游戏设置

| 模块 | 页面 | 功能 | 原版实现 | 数据来源 | 交互行为 | 数据保存 | 关联 | Tauri 迁移方案 | 当前状态 | 技术难点 |
|---|---|---|---|---|---|---|---|---|---|---|
| 游戏设置 | GameSettingPage | 每个游戏的安装路径、版本、音轨、HDR、启动参数等入口 | `Features/GameSetting/GameSettingPage.xaml.cs` | Settings/HoYoPlay | 进入配置、调整 | Settings | Launcher | 前端设置页 + Rust 命令 | 待实现 | 按游戏动态配置 |
| 游戏设置 | GenshinHDRLuminanceSettingDialog | 原神 HDR 亮度注册表设置 | `Features/GameSetting/GenshinHDRLuminanceSettingDialog.xaml` | 注册表 | 滑动/确认 | 注册表 | 启动游戏 | Windows crate 注册表封装 | Placeholder | 需确认注册表路径和值含义 |

## 4. 截图与捕获

| 模块 | 页面 | 功能 | 原版实现 | 数据来源 | 交互行为 | 数据保存 | 关联 | Tauri 迁移方案 | 当前状态 | 技术难点 |
|---|---|---|---|---|---|---|---|---|---|---|
| 截图 | ScreenshotPage | 文件监视器、按日期分组、多选、打开/复制/转 JPG/资源管理器打开/删除、批量转换、外部文件夹管理 | `Features/Screenshot/ScreenshotPage.xaml.cs:1-695` | 游戏截图目录 + `external_screenshot_folder_{biz}` | 浏览、筛选、多选、右键操作 | Settings | 图片查看器 | Rust 文件扫描 + 前端网格 | 部分完成（计划） | 文件缩略图/大量图片性能 |
| 截图 | ImageViewWindow / ImageViewWindow2 | 图片查看、叠加控件、缩放、信息、删除、复制 | `Features/Screenshot/ImageViewWindow2.xaml.cs` ~1200 行 | 图片文件 | 查看、切换、工具操作 | 文件 | 截图页 | Tauri 图片查看页 | 待实现 | 图像格式与缩放体验 |
| 截图 | ImageBatchConvertWindow | 批量转换 PNG/AVIF/JXL，质量设置 | `ImageBatchConvertWindow.xaml.cs:1-909` | 图片文件 | 选择、转换、进度 | 文件 | 截图页 | Rust 图像处理或 Placeholder | Placeholder | 原版依赖 Codec/Win2D/exe |
| 截图 | ScreenCaptureService | Windows.Graphics.Capture、DWM 边框裁剪、HDR MaxCLL、Win2D 色彩转换、Alt+D 截图、PNG/AVIF/JXL/XMP | `Features/Screenshot/ScreenCaptureService.cs` 555 行 | 系统 API | 全局热键触发 | 图片文件 | 设置、托盘 | Placeholder + Alt+D 入口 | Placeholder | Windows.Graphics.Capture Rust 化难度高 |
| 截图 | ScreenshotFolderManageDialog | 外部截图目录增删改、备份 | `ScreenshotFolderManageDialog.xaml.cs` | Settings | 添加/移除/打开 | Settings | 截图页 | Rust 目录管理 + 前端对话框 | 待实现 | 简单 |

## 5. 抽卡记录

| 模块 | 页面 | 功能 | 原版实现 | 数据来源 | 交互行为 | 数据保存 | 关联 | Tauri 迁移方案 | 当前状态 | 技术难点 |
|---|---|---|---|---|---|---|---|---|---|---|
| 抽卡 | GachaLogPage | 按 UID/链接更新、全量同步、米游社/HoYoLAB 同步、云游戏、复制 URL、语言、删除、导出 JSON/Excel、导入、卡池选择、统计 | `Features/Gacha/GachaLogPage.xaml.cs` 1119 行 | `GachaLogUrl` + 各游戏 gacha 表 | 多菜单/弹窗操作 | SQLite + Setting | 统计卡/工具箱 | 前端页面 + Rust DB，API 同步 Placeholder | Placeholder（计划） | 官方接口与 URL 获取流程 |
| 抽卡 | GachaStatsCard / ZZZGachaStatsCard | 五星/六星统计、保底进度、图表 | `Controls/ColorRectChart`, stats cards | gacha 表 | 图表悬停 | 无 | 抽卡页 | ECharts 前端图表 | 待实现 | 数据字段语义需对齐 |
| 抽卡 | GenshinBeyondGachaPage | 原神「梦真一掷」抽卡 | `Features/Gacha/GenshinBeyondGachaPage.xaml.cs` | `GenshinBeyondGachaItem`/Info | 独立页面 | SQLite | 主导航 | 前端页面 + Rust DB | Placeholder | 新玩法协议不明确 |
| 抽卡 | UIGF4GachaWindow | UIGF v3/v4 跨游戏归档导入导出 | `Features/Gacha/UIGF/` | JSON 文件 | 导入/导出/选择 | SQLite/文件 | 工具箱 | Rust JSON 解析 + 前端窗口 | Placeholder | 格式复杂 |
| 抽卡 | CloudGameGachaWindow | 从云游戏 WebView2 获取抽卡链接 | `Features/CloudGame/CloudGameService.cs` | 云游戏进程/WebView | 链接提取 | 无 | 抽卡页 | Placeholder | Placeholder | 云游戏进程依赖 |
| 抽卡 | ZZZGachaInfoWindow | 角色池信息抓取、多语言、导出、跳转 | `ZZZGachaInfoWindow.xaml.cs` 476 行 | WebView2 响应拦截 | 抓取/导出/跳转 | `ZZZGachaInfo` | 工具箱 | Placeholder | Placeholder | WebView2 网络拦截 |

## 6. 游戏记录 / 工具箱

| 模块 | 页面 | 功能 | 原版实现 | 数据来源 | 交互行为 | 数据保存 | 关联 | Tauri 迁移方案 | 当前状态 | 技术难点 |
|---|---|---|---|---|---|---|---|---|---|---|
| 记录 | GameRecordPage | 同意协议、Web 登录、手动 Cookie、角色选择/刷新/复制/删除、设备指纹、面板折叠、战统窗口 | `GameRecordPage.xaml.cs` 623 行、`GameRecordService.cs` 1433 行 | `GameRecordUser`/`GameRecordRole`, HoYoLAB/Hyperion API | 登录、选择、刷新、跳转 | SQLite（Cookie 明文） | 子页 | 前端页面 + Rust 凭据安全存储 | Placeholder | Cookie 原版明文，新项目不得照搬 |
| 记录 | Genshin subpages | 旅行者日志、深境螺旋、幻想真境剧诗、幽境危战 | `Features/GameRecord/Genshin/*.xaml` | 对应记录表/API | 页面导航、刷新 | SQLite JSON 缓存 | GameRecordPage | 前端子页 + Rust 缓存表 | Placeholder | 字段多，API 限流 |
| 记录 | StarRail subpages | 开拓日历、模拟宇宙、忘却之庭、虚构叙事、末日幻影、挑战巅峰 | `Features/GameRecord/StarRail/*.xaml` | 对应记录表/API | 页面导航、刷新 | SQLite JSON 缓存 | GameRecordPage | 前端子页 + Rust 缓存表 | Placeholder | 字段多 |
| 记录 | ZZZ subpages | 邦布月度报告、式舆防卫战、危局强袭战 | `Features/GameRecord/ZZZ/*.xaml` | 对应记录表/API | 页面导航、刷新 | SQLite JSON 缓存 | GameRecordPage | 前端子页 + Rust 缓存表 | Placeholder | 字段多 |
| 记录 | BattleChronicleWindow | 原神战统独立窗口 | `Features/GameRecord/BattleChronicleWindow.xaml` | API | 打开/查看 | 缓存 | GameRecordPage | Tauri WebviewWindow | Placeholder | 外部内容 |
| 记录 | BBSWebBridge | 米游社 WebView2 JS 桥，cookie/token/header/动态 secret/CDP 截图 | `BBSWebBridge.xaml.cs` 709 行 | WebView2 | 页面内 JS 调用 | 内存 | 登录/记录 | 不迁移；以安全 WebviewWindow 替代 | Placeholder | 安全边界冲突 |
| 记录 | DailyNoteButton | 四游戏每日便签 | `Features/GameRecord/DailyNote/DailyNoteButton.xaml.cs` | API/内存缓存 | 悬停/点击 | IMemoryCache | 记录页 | Rust 缓存 + 前端组件 | Placeholder | API |

## 7. 时长统计

| 模块 | 页面 | 功能 | 原版实现 | 数据来源 | 交互行为 | 数据保存 | 关联 | Tauri 迁移方案 | 当前状态 | 技术难点 |
|---|---|---|---|---|---|---|---|---|---|---|
| 时长 | PlayTimeRecordService | CLI `playtime` 启动第二进程跟随游戏退出，记录原始事件 | `PlayTimeRecordService.cs:185-270` | 进程 ID | 后台跟随 | `PlayTimeItem` → `PlayTimeStats` v21 | Launcher | Rust 进程监控 + DB | 部分完成（计划） | 进程退出监听跨平台 |
| 时长 | PlayTimeStatsDialog | 日历热力图、柱状图、会话列表、总计 | `PlayTimeStatsDialog.xaml.cs` 500 行、Charts/ | DB | 悬停、切换统计 | DB | Launcher | ECharts/自绘 SVG + Rust 查询 | 待实现 | 图表还原 |
| 时长 | StartGameAction | 启动游戏后无动作/最小化/隐藏托盘 | `MainWindow.xaml.cs:87-101` | Setting | 自动执行 | Settings | Launcher/托盘 | Rust 窗口命令 + Tauri tray | 部分完成（计划） | 托盘插件 |

## 8. 背景与外观

| 模块 | 页面 | 功能 | 原版实现 | 数据来源 | 交互行为 | 数据保存 | 关联 | Tauri 迁移方案 | 当前状态 | 技术难点 |
|---|---|---|---|---|---|---|---|---|---|---|
| 背景 | AppBackground | 图片轮播、视频背景、VP9、音量、消息驱动切换 | `Features/Background/AppBackground.xaml.cs` ~650 行 | `BackgroundService` | 自动轮播、拖放、切换、播放暂停 | Settings/缓存 | 首页 | CSS 背景 + Rust 缓存管理 | 部分完成（计划） | 视频背景与 Mica/Acrylic |
| 背景 | BackgroundViewPage | 背景管理网格，图片/视频筛选，时间/大小排序，多选删除，MD5 去重 | `BackgroundViewPage.xaml.cs` 401 行 | 缓存目录 | 筛选/排序/删除/打开/复制 | 文件 | 设置 | 前端管理器 + Rust 文件命令 | 待实现 | 简单，但页面较大 |
| 背景 | BackgroundViewWindow | 背景管理独立窗口 | `Features/Background/BackgroundViewWindow.xaml` | 同上 | 打开 | 无 | 设置 | 独立 WebviewWindow | 待实现 | 无 |
| 外观 | AccentColorHelper / SystemBackdropHelper | 从背景取主题色、Mica/Acrylic/透明背景、系统 UI | `Helpers/*` | 背景像素/系统 | 自动变化 | Settings | 全局 | CSS 变量 + 取色 Rust | Placeholder | 系统材质与取色 |

## 9. 设置

| 模块 | 页面 | 功能 | 原版实现 | 数据来源 | 交互行为 | 数据保存 | 关联 | Tauri 迁移方案 | 当前状态 | 技术难点 |
|---|---|---|---|---|---|---|---|---|---|---|
| 设置 | SettingPage | 九组导航：About/General/Download/FileManage/Screenshot/Hotkey/Gamepad/Advanced/Toolbox | `Features/Setting/SettingPage.xaml:42-99`, `.cs:26-46` | Settings | 切换分组 | DB | 全局 | Vue Router 子路由 | 待实现 | 无 |
| 设置 | AboutSetting | 版本、预览版、检查更新、链接 | `AboutSetting.xaml.cs` | Release API | 点击 | Settings | UpdateWindow | 前端设置 + Rust 版本信息 | 待实现 | 更新逻辑 Placeholder |
| 设置 | GeneralSetting | 语言、关闭窗口行为、账号切换器、视觉效果链接 | `GeneralSetting.xaml.cs` | Settings | 下拉/单选/开关 | Settings | 全局 | 前端表单 + Rust set_setting | 待实现 | 语言资源需导入 |
| 设置 | DownloadSetting | 默认安装路径、硬链接、限速 | `DownloadSetting.xaml.cs` | Settings/RPC | 路径选择、输入、开关 | Settings | RPC | Rust 目录命令 + Placeholder 限速 | Placeholder | 限速在 RPC |
| 设置 | FileManageSetting | 用户数据目录、打开目录、删除全部设置、备份 DB、打开日志、清缓存 | `FileManageSetting.xaml.cs` 447 行 | 文件/DB | 确认弹窗、选择 | 文件/DB | 全局 | Rust 文件命令 + 确认对话框 | 部分完成（计划） | 危险操作需确认 |
| 设置 | ScreenshotSetting | 截图热键、格式/质量、SDR、剪贴板、色彩管理、目录、测试截图、缩略图缓存 | `ScreenshotSetting.xaml.cs` 455 行 | Settings | 表单/测试 | Settings | 截图 | 前端表单 + Rust Placeholder | 部分完成（计划） | 捕获 API |
| 设置 | HotkeySetting / HotkeyManager | Alt+S 显示主窗、Alt+D 截图、冲突检测 | `HotkeyManager.cs` | RegisterHotKey | 输入热键 | Settings | 全局 | Placeholder 保留编辑 UI | Placeholder | 全局热键需 Windows API |
| 设置 | GamepadControlSetting | 手柄开关、模拟输入、guide/share 按钮映射、实时测试 | `GamepadControlSetting.xaml.cs`, `GamepadController.cs` ~750 行 | GameInput | 开关、映射、测试 | Settings | Overlay | Placeholder | Placeholder | GameInput SDK |
| 设置 | AdvancedSetting | URL 协议注册/测试、RPC 状态、后台运行 | `AdvancedSetting.xaml.cs:73-204` | 注册表/进程 | 注册、测试、启停 | 注册表/Settings | RPC | Rust 注册表 + Placeholder RPC | Placeholder | 注册表安全 |
| 设置 | ToolboxSetting | ZZZGachaInfo、UIGF4、ImageViewWindow2 工具入口 | `ToolboxSetting.xaml.cs` | 无 | 打开工具窗口 | 无 | 抽卡/截图 | 前端工具入口 + Placeholder 窗口 | Placeholder | 依赖第三方数据 |

## 10. 窗口、系统与其他

| 模块 | 页面 | 功能 | 原版实现 | 数据来源 | 交互行为 | 数据保存 | 关联 | Tauri 迁移方案 | 当前状态 | 技术难点 |
|---|---|---|---|---|---|---|---|---|---|---|
| 窗口 | MainWindow / MainView | 无边框主窗、自定义标题栏、系统托盘、启动动作、更新轮询 | `MainWindow.xaml.cs`, `MainView.xaml.cs` | 系统/Setting | 最小化/最大化/关闭 | 窗口状态 | 全局 | Tauri 无边框 + 前端标题栏 + 窗口状态持久化 | 部分完成（计划） | 拖拽权限已知坑 |
| 窗口 | WelcomeWindow | WebView2/WebP/权限/系统版本检查，设置用户数据目录 | `WelcomeWindow.xaml.cs:90-266` | 系统 | 向导 | config.ini | 启动 | 首次运行向导 | 待实现 | 系统检测 |
| 窗口 | NoPermissionWindow | 无写权限提示 | `Features/ViewHost/NoPermissionWindow.xaml` | 系统 | 提示退出 | 无 | 启动 | 待实现 | 待实现 | 简单 |
| 窗口 | SystemTrayWindow | 托盘图标、左键显示、右键菜单、退出 | `SystemTrayWindow.xaml.cs` | Setting | 托盘交互 | Settings | 启动动作 | Tauri Tray 插件 | Placeholder | 插件未加入 |
| 窗口 | OverlayWindow / RunningGameService | WinEvent 监听游戏、覆盖游戏客户区、游戏内通知 | `Features/Overlay/`, `Services/RunningGameService.cs` | User32 | 自动显示 | 无 | 记录/公告 | Placeholder | Placeholder | WinEvent/窗口定位 |
| 窗口 | SimulateInputTipsWindow | 手柄模拟输入提示 | `Features/GamepadControl/SimulateInputTipsWindow.xaml` | 手柄 | 测试 | 无 | 设置 | Placeholder | Placeholder | GameInput |
| 协议 | UrlProtocolService | 注册 `starward://`，处理 startgame/playtime/test | `Services/UrlProtocolService.cs:20-115` | 注册表/命令行 | 外部调用 | 注册表 | 启动/时长 | Rust 注册表 + 深链处理 | Placeholder | 安装器与注册表 |
| 日志 | LogUploadService | 每 5 分钟上传日志，设备/会话头 | `Services/LogUploadService.cs` | 日志文件 | 后台 | 无 | 更新 | 不在首版实现 | Placeholder | 隐私与端点 |
| 启动 | CLI 动词 | `rpc`, `playtime`, `startgame`, `starward://test/` | `App.xaml.cs:72-143` | 命令行 | 命令行调用 | 无 | 多模块 | Rust CLI 参数解析 | Placeholder | 与 GUI 生命周期耦合 |
| 设备 | AppConfig.Common | DeviceId = MD5(BIOS + MachineGuid + MachineName)，SessionId UUIDv7 | `AppConfig.Common.cs:23-29` | 注册表 | 自动生成 | Settings | HTTP 头 | Rust WMI/注册表/UUID | Placeholder | MachineGuid 读取 |

## 11. 状态汇总（2026-12-13 首版骨架后）

- 已实现（真实）：独立 SQLite 初始化/迁移、游戏分类列表、设置读写、数据路径、截图目录扫描、数据库备份、时长会话记录/列表、游戏进程检测；无边框窗口与自定义标题栏；原版图标/字体资源复用。
- 部分完成：主导航、首页 Launcher 布局与入口、Settings 四组真实/半真实表单、Screenshots 页面（真实扫描 + 模拟展示）、PlayTimeStats 页面、GameSettings 页面、ToolWindow 结构页。
- Placeholder：安装/更新/公告 WebView、账号与凭据、官方 API 抽卡/记录、14 个记录子页数据、截图捕获/批量转换、全局热键、手柄、托盘、URL 协议、覆盖层、视频背景。所有 Placeholder 保留原版结构与入口。
- 未开始：真实官方 API 对接、RPC 安装引擎、凭据安全存储、Windows 系统级能力完整实现。

本清单是验收基准。每完成一项必须更新状态；Placeholder 不计入真实完成数量。
