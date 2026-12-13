# 原版 Starward 页面与导航清单

> 基于 `F:\tools\Starward\src\Starward\Features` 下 79 个 XAML 与官方 README 截图，2026-12-13。
> 目标：新项目所有页面、弹窗、菜单、抽屉、设置分组都在此表可追溯；Tauri 路由列是迁移目标。

## 1. 根窗口与导航层级

```text
App
├── MainWindow（无边框主窗口）
│   └── MainView（NavigationView LeftCompact 56px）
│       ├── AppBackground（全屏背景）
│       ├── GameSelector（左上游戏图标栏/抽屉）
│       ├── Frame
│       │   ├── GameLauncherPage
│       │   ├── GameSettingPage
│       │   ├── ScreenshotPage
│       │   ├── GachaLogPage
│       │   ├── GameRecordPage
│       │   │   └── 14 个记录子页
│       │   ├── SelfQueryPage
│       │   └── GenshinBeyondGachaPage
│       └── SettingPage（NavigationView 内置设置入口）
│           └── 9 个设置分组
├── SystemTrayWindow
├── WelcomeWindow / NoPermissionWindow
└── 功能窗口与对话框（见第 4、5 节）
```

## 2. 主导航页面

| 顺序 | 原版页面 | XAML | Tauri 路由 | 可见条件 | 新项目状态 |
|---|---|---|---|---|---|
| 1 | GameLauncherPage | `Features/GameLauncher/GameLauncherPage.xaml` | `/launcher` | 所有游戏 | 待实现 |
| 2 | GameSettingPage | `Features/GameSetting/GameSettingPage.xaml` | `/game-settings` | 大部分游戏 | 待实现 |
| 3 | ScreenshotPage | `Features/Screenshot/ScreenshotPage.xaml` | `/screenshots` | 大部分游戏 | 待实现 |
| 4 | GachaLogPage | `Features/Gacha/GachaLogPage.xaml` | `/gacha` | 原神/星铁/绝区零 | 待实现 |
| 5 | GameRecordPage | `Features/GameRecord/GameRecordPage.xaml` | `/records` | 大部分游戏 | 待实现 |
| 6 | SelfQueryPage | `Features/SelfQuery/SelfQueryPage.xaml` | `/self-query` | 原神/星铁/绝区零 | 待实现 |
| 7 | GenshinBeyondGachaPage | `Features/Gacha/GenshinBeyondGachaPage.xaml` | `/beyond-gacha` | 原神国服/全球 | Placeholder |
| 8 | Settings | `Features/Setting/SettingPage.xaml` | `/settings` | 固定入口 | 待实现 |

`GameFeatureConfig.SupportedPages` 按 game biz 控制页面显隐；新项目用 `game.capabilities` 数组驱动。

## 3. 二级与三级页面

### 3.1 GameRecordPage 内部导航

| 游戏 | 页面 | XAML | Tauri 路由建议 |
|---|---|---|---|
| Genshin | BattleChronicle（独立窗口） | `Features/GameRecord/BattleChronicleWindow.xaml` | `/records/battle-chronicle` 或独立窗口 |
| Genshin | TravelersDiaryPage | `Features/GameRecord/Genshin/TravelersDiaryPage.xaml` | `/records/genshin/travelers-diary` |
| Genshin | SpiralAbyssPage | `Features/GameRecord/Genshin/SpiralAbyssPage.xaml` | `/records/genshin/spiral-abyss` |
| Genshin | ImaginariumTheaterPage | `Features/GameRecord/Genshin/ImaginariumTheaterPage.xaml` | `/records/genshin/imaginarium-theater` |
| Genshin | StygianOnslaughtPage | `Features/GameRecord/Genshin/StygianOnslaughtPage.xaml` | `/records/genshin/stygian-onslaught` |
| StarRail | TrailblazeCalendarPage | `Features/GameRecord/StarRail/TrailblazeCalendarPage.xaml` | `/records/starrail/trailblaze-calendar` |
| StarRail | SimulatedUniversePage | `Features/GameRecord/StarRail/SimulatedUniversePage.xaml` | `/records/starrail/simulated-universe` |
| StarRail | ForgottenHallPage | `Features/GameRecord/StarRail/ForgottenHallPage.xaml` | `/records/starrail/forgotten-hall` |
| StarRail | PureFictionPage | `Features/GameRecord/StarRail/PureFictionPage.xaml` | `/records/starrail/pure-fiction` |
| StarRail | ApocalypticShadowPage | `Features/GameRecord/StarRail/ApocalypticShadowPage.xaml` | `/records/starrail/apocalyptic-shadow` |
| StarRail | ChallengePeakPage | `Features/GameRecord/StarRail/ChallengePeakPage.xaml` | `/records/starrail/challenge-peak` |
| ZZZ | InterKnotMonthlyReportPage | `Features/GameRecord/ZZZ/InterKnotMonthlyReportPage.xaml` | `/records/zzz/interknot-monthly` |
| ZZZ | ShiyuDefensePage | `Features/GameRecord/ZZZ/ShiyuDefensePage.xaml` | `/records/zzz/shiyu-defense` |
| ZZZ | DeadlyAssaultPage | `Features/GameRecord/ZZZ/DeadlyAssaultPage.xaml` | `/records/zzz/deadly-assault` |
| 通用 | UpdateDeviceInfo 操作 | `GameRecordPage.xaml.cs:570-605` | 按钮，不单独路由 |

### 3.2 SettingPage 内部分组

| 顺序 | 分组 | XAML | Tauri 路由 |
|---|---|---|---|
| 1 | AboutSetting | `Features/Setting/AboutSetting.xaml` | `/settings/about` |
| 2 | GeneralSetting | `Features/Setting/GeneralSetting.xaml` | `/settings/general` |
| 3 | DownloadSetting | `Features/Setting/DownloadSetting.xaml` | `/settings/download` |
| 4 | FileManageSetting | `Features/Setting/FileManageSetting.xaml` | `/settings/file-manage` |
| 5 | ScreenshotSetting | `Features/Setting/ScreenshotSetting.xaml` | `/settings/screenshot` |
| 6 | HotkeySetting | `Features/Setting/HotkeySetting.xaml` | `/settings/hotkey` |
| 7 | GamepadControlSetting | `Features/Setting/GamepadControlSetting.xaml` | `/settings/gamepad` |
| 8 | AdvancedSetting | `Features/Setting/AdvancedSetting.xaml` | `/settings/advanced` |
| 9 | ToolboxSetting | `Features/Setting/ToolboxSetting.xaml` | `/settings/toolbox` |

## 4. 独立窗口

| 原版窗口 | XAML | 用途 | Tauri 方案 |
|---|---|---|---|
| MainWindow | `Features/ViewHost/MainWindow.xaml` | 主窗口 | `main` window |
| SystemTrayWindow | `Features/ViewHost/SystemTrayWindow.xaml` | 托盘图标与菜单 | Tray 插件 + 隐藏窗口 |
| WelcomeWindow | `Features/ViewHost/WelcomeWindow.xaml` | 首次运行向导 | `/welcome` 路由/独立窗口 |
| NoPermissionWindow | `Features/ViewHost/NoPermissionWindow.xaml` | 无权限提示 | `/no-permission` |
| UpdateWindow | `Features/Update/UpdateWindow.xaml` | 更新进度与说明 | `/update` 独立窗口 |
| GameNoticeWindow | `Features/GameLauncher/GameNoticeWindow.xaml` | 公告 WebView | `/notice` 独立窗口 |
| BattleChronicleWindow | `Features/GameRecord/BattleChronicleWindow.xaml` | 战统 | `/battle-chronicle` |
| BackgroundViewWindow | `Features/Background/BackgroundViewWindow.xaml` | 背景管理 | `/background-manager` |
| CloudGameGachaWindow | `Features/Gacha/CloudGameGachaWindow.xaml` | 云游戏抽卡链接 | `/cloud-gacha` Placeholder |
| UIGF4GachaWindow | `Features/Gacha/UIGF/UIGF4GachaWindow.xaml` | UIGF 归档 | `/uigf` Placeholder |
| ZZZGachaInfoWindow | `Features/Gacha/ZZZGachaToolbox/ZZZGachaInfoWindow.xaml` | 角色池信息 | `/zzz-gacha-info` Placeholder |
| SimulateInputTipsWindow | `Features/GamepadControl/SimulateInputTipsWindow.xaml` | 手柄输入测试 | `/gamepad-test` Placeholder |
| OverlayWindow | `Features/Overlay/OverlayWindow.xaml` | 游戏内覆盖层 | Placeholder |
| ScreenCaptureInfoWindow | `Features/Screenshot/ScreenCaptureInfoWindow.xaml` | 截图结果/测试 | `/capture-info` |
| ImageViewWindow / ImageViewWindow2 | `Features/Screenshot/ImageViewWindow*.xaml` | 图片查看器 | `/image-viewer` |
| ImageBatchConvertWindow | `Features/Screenshot/ImageBatchConvertWindow.xaml` | 批量转换 | `/batch-convert` Placeholder |
| TestUrlProtocolWindow | `Features/UrlProtocol/TestUrlProtocolWindow.xaml` | URL 协议调试 | `/url-protocol-test` Placeholder |

## 5. 对话框、菜单、浮层

| 原版组件 | XAML/位置 | 用途 |
|---|---|---|
| MainWindowCloseDialog | `Features/ViewHost/MainWindowCloseDialog.xaml` | 关闭前确认/启动行为 |
| InstallGameDialog | `Features/GameInstall/InstallGameDialog.xaml` | 安装游戏 |
| PreDownloadDialog | `Features/GameInstall/PreDownloadDialog.xaml` | 预下载 |
| DeleteGachaLogDialog | `Features/Gacha/DeleteGachaLogDialog.xaml` | 删除抽卡记录 |
| DX12IntroDialog | `Features/GameLauncher/DX12IntroDialog.xaml` | DX12 介绍 |
| GameLauncherSettingDialog | `Features/GameLauncher/GameLauncherSettingDialog.xaml` | 4 页启动器设置 |
| GenshinHDRLuminanceSettingDialog | `Features/GameSetting/GenshinHDRLuminanceSettingDialog.xaml` | HDR 亮度 |
| PlayTimeStatsDialog | `Features/PlayTime/PlayTimeStatsDialog.xaml` | 时长统计 |
| ScreenshotFolderManageDialog | `Features/Screenshot/ScreenshotFolderManageDialog.xaml` | 截图目录管理 |
| GachaLogPage 内联 ContentDialog | `GachaLogPage.xaml.cs` | URL 输入、删除、语言等 |
| GameRecordPage 内联 ContentDialog | `GameRecordPage.xaml.cs` | Cookie、协议、角色等 |
| SelfQueryPage 内联 ContentDialog | `SelfQueryPage.xaml.cs` | 自查询参数 |
| FileManageSetting 内联 ContentDialog | `FileManageSetting.xaml.cs` | 数据目录/删除设置确认 |
| GameAccountSwitcher 内联 ContentDialog | `Features/GameAccount/GameAccountSwitcher.xaml.cs` | 账号切换 |
| Tray context menu | `SystemTrayWindow.xaml:17-40` | 显示/退出 |
| Background filter/sort menu | `BackgroundViewPage` | 图片/视频、时间/大小 |
| Gacha update SplitButton menu | `GachaLogPage.xaml:45-278` | 更新/导出/导入工具 |
| Game role / cookie flyout | `GameRecordPage.xaml:96-251` | 角色切换、Cookie 操作 |
| Login menu | `GameLauncher`/`GameRecord` | 登录入口 |
| Banner FlipView | `GameBannerAndPost.xaml` | 横幅轮播 |

## 6. 页面跳转关系

- 主导航切换 → `MainView.NavigateTo(tag)` → 对应 Page，非首页遮罩变深。
- 首页公告卡片 → `GameNoticeWindow`；横幅 → 公告或活动链接。
- 首页 Start Game → `GameLauncherService.StartGameAsync` → `GameStartedMessage` → 窗口动作。
- 首页设置齿轮/启动器设置 → `GameLauncherSettingDialog`。
- 首页时长按钮 → `PlayTimeStatsDialog`。
- 主页游戏图标 → `GameSelector` 双击切换并启动。
- 设置 → 关于页检查更新 → `UpdateWindow`。
- 设置 → Toolbox → `ZZZGachaInfoWindow` / `UIGF4GachaWindow` / `ImageViewWindow2`。
- 截图页 → 图片查看器 / 批量转换 / 文件夹管理 / 截图捕获信息。
- 抽卡页 → 删除/导入/导出/UIGF/云游戏/工具箱。
- 记录页 → 14 个子页 / 战统窗口 / 设备信息更新 / 登录。
- URL 协议 → `startgame` / `playtime` / `test`。

## 7. 新项目路由实现对照

| 原版层级 | 新项目路由 | 组件 | 状态 |
|---|---|---|---|
| GameLauncherPage | `/launcher` | `LauncherView.vue` | 部分完成 |
| GameSettingPage | `/game-settings` | `GameSettingsView.vue` | 部分完成 |
| ScreenshotPage | `/screenshots` | `ScreenshotsView.vue` | 部分完成 |
| GachaLogPage | `/gacha` | `GachaView.vue` | Placeholder |
| GameRecordPage | `/records` | `RecordsView.vue` | Placeholder |
| SelfQueryPage | `/self-query` | `SelfQueryView.vue` | Placeholder |
| GenshinBeyondGachaPage | `/beyond-gacha` | `BeyondGachaView.vue` | Placeholder |
| SettingPage + 9 组 | `/settings/*` | `SettingsView.vue` + 4 个真实分组 + 通用 Placeholder | 部分完成 |
| 14 个 GameRecord 子页 | `/records/:game/:page` | `RecordSubPageView.vue` | Placeholder（数据驱动） |
| 19 个独立窗口/工具 | `/tools/:tool` | `ToolWindowView.vue` + `PlayTimeStatsView.vue` | Placeholder / 部分完成 |

## 8. 迁移优先级

1. 主窗口 + 主导航 + 首页 Launcher（视觉核心）。
2. Settings 九组页面（大量真实可操作表单）。
3. Screenshot 页面与图片查看器（本地文件可真实实现）。
4. GachaLog / PlayTimeStats（DB 可真实实现，API Placeholder）。
5. GameRecord 主页与 14 个子页（统一结构化 Placeholder + 缓存框架）。
6. 独立窗口、工具箱、高级系统能力 Placeholder。
