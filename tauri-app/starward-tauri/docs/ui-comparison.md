# Starward Tauri Edition — UI 对照记录

> 创建时间：2026-12-13。

## 参考来源

- 原项目 README 截图 URL：`https://github.com/user-attachments/assets/d1704d44-fadd-4672-aade-c09584b7f16c`
- 本地参考副本：`.ai-workspace/references/original-readme-screenshot-1200.png`（由原 README 截图转码缩放到 1200×676）。
- 原项目本地未发现 `Starward.exe`、MSIX 或构建目录，无法启动原版逐页截图；后续以 XAML/ViewModel 与官方截图为依据。

## 已确认视觉事实（来自官方截图）

| 项目 | 观察 |
|---|---|
| 窗口 | 无系统标题栏，疑似 WinUI 自定义标题栏；圆角窗口；右上角最小化/最大化/关闭按钮 |
| 截图比例 | 1778×1001 原始参考，约 16:9；缩略对照图 1200×676 |
| 主背景 | 当前游戏全屏视觉图，覆盖整个内容区，左侧导航栏上方也可见暗化背景 |
| 左侧导航 | 窄竖条，宽约 50/1200；顶部四方格菜单图标；下方依次为家庭/信息/截图/抽卡/记录/启动器等图标；左下角设置齿轮 |
| 顶部账号 | 左上角横排多个游戏账号头像，末尾为添加/切换按钮 |
| 主内容 | 左下角半透明深色卡片：Events / Notices / Info 三个 Tab、公告列表、右侧喇叭图标 |
| 右下操作 | 深色半透明「3h 27m」时长胶囊，米色圆角「Start Game」启动按钮，按钮内右侧齿轮设置 |
| 视觉语言 | 大图导向、半透明深色浮层、白色文字、米色主按钮、极窄侧边栏、无传统标题栏 |

## 待对照页面

- 启动器主页：Events/Notices/Info、账号切换、公告、启动设置、时长。
- 游戏记录页及各子页。
- 抽卡记录页、统计卡与工具窗口。
- 截图页、图片查看、批量转换、文件夹管理。
- 设置页各分组：General、Download、Gamepad、Hotkey、Screenshot、File manage、Toolbox、Advanced、About。
- 背景管理页/窗口、更新窗口、欢迎窗口、系统托盘窗口、无权限窗口、关闭确认弹窗、URL 协议测试窗口。

## 当前实现对照（未运行态验收）

| 区域 | 原版官方截图 | 当前实现 | 差异 |
|---|---|---|---|
| 窗口 | 无边框、圆角、约 16:9 | `decorations: false`，1200×720，无边框 | 圆角需运行时确认；未启用系统材质 |
| 侧边栏 | 约 50px 透明暗色竖栏 | 56px 半透明导航，7 项图标 + 设置 | 已使用原版 Segoe Fluent Icons 字体与 glyph；尺寸待运行对照 |
| 游戏头像 | 左上横排多个头像 | 左上游戏图标栏 | 已使用原版 `Starward.Assets` 游戏图标；尚未实现双击启动和拖拽排序 |
| 首页背景 | 当前游戏大图 | CSS 渐变近似 + 原版 logo 半透明水印 | 缺少真实游戏背景图和视频背景 |
| 公告卡 | 左下 380px 左右半透明卡片，三 Tab | 左下 380px 卡片，三 Tab 与列表 | 文字为本地示例，尺寸接近；字体/圆角待运行对照 |
| 启动区 | 右下时长胶囊 + 米色启动按钮 + 齿轮 | 已实现对应控件和启动设置浮层 | 启动行为为 Placeholder；时长为固定占位文本 |
| 标题栏 | 右上最小化/最大化/关闭 | 自定义标题栏三按钮 | 拖拽已声明 capability，运行时未验证 |

## 运行态冒烟验收（2026-12-13）

用 `pnpm tauri dev` 启动新项目并通过 Computer Use 观察：

| 项目 | 结果 |
|---|---|
| 启动 | 应用正常启动，标题栏与自绘窗口按钮可见 |
| 首页 | 左上游戏头像栏、原版字体图标、左下三 Tab 公告卡、右下时长/启动按钮均正常渲染 |
| 游戏图标 | 使用原版 Starward.Assets 图标，正常显示 |
| 版本 | 修复后显示 5.5.0（首轮发现所有游戏版本被错误写成 5.5.0，已修正 seed 逻辑并重建 DB） |
| 导航 | 逐一验证 8 个主路由与设置路由均可切换：`/launcher`、`/game-settings`、`/screenshots`、`/gacha`、`/records`、`/self-query`、`/beyond-gacha`、`/settings/*` |
| 设置页 | 九组设置导航正常；通用设置、文件管理、截图设置表单可操作 |
| 数据库 | `%APPDATA%\starward-tauri\starward.db` 实际创建；games 表 seed 成功；独立目录，不影响原版 Starward |

已知差异：与原版官方截图相比，背景仍为 CSS 渐变，缺少真实游戏背景/视频背景；首页右下"启动器模块状态"卡片为新项目额外诊断面板，后续应逐步隐藏或替换为真实公告/横幅内容。

## 二次运行态验收（2026-12-13，最终 Release）

用最终 Release 构建重新启动并通过 Computer Use 逐项检查：

| 检查项 | 结果 |
|---|---|
| 原神 | `5.5.0 · Genshin`，公告 `Genshin Impact Version 5.5 Preview` |
| 星穹铁道 | `3.2.0 · Star Rail`，公告 `Honkai: Star Rail Version 3.2 Preview` |
| 绝区零 | `1.7.0 · ZZZ`，公告 `Zenless Zone Zero Version 1.7 Preview` |
| 崩坏3 | `7.0.0 · Honkai 3`，公告 `Honkai Impact 3rd Event Preview` |
| SQLite | 四个游戏版本分别正确落库，无统一 5.5.0 污染 |

发现并修复的问题：首轮公告列表写死为原神内容，切换游戏后标题版本变化但公告不变。已改为按 `currentGame.id` 生成公告数据，并重新构建验证。

## 运行态验收注意事项

- CUA 按名称绑定 `"Starward"` 时会误匹配到系统已安装的原版 Starward（`D:\programs\Starward\app-0.18.2\Starward.exe`），后续必须使用新项目 pid 精确绑定。
- 测试期间生成的 `starward-tauri` SQLite 测试库已删除，避免错误 seed 数据残留；下次启动会按修正后的 seed 重建。

## 抽卡页重做（用户反馈差距过大后）

按原版 `GachaLogPage.xaml` / `GachaStatsCard.xaml` 重做 `/gacha`：

- 移除错误的数据表格，改为原版横向卡池统计卡片。
- 每张卡包含：卡池名+抽数、时间范围、5★ 平均、5★/4★/3★ 统计（原版配色）、5★/4★ Segmented 切换、物品列表（名称+up!+保底次数）。
- 顶部还原：UID 下拉、更新 SplitButton（保存 URL/全部/输入 URL/云游戏菜单）、设置 Flyout（复制 URL/缓存/语言/导入导出 UIGF/隐藏卡池/删除记录）、物品统计侧栏按钮。
- 复用原版稀有度背景/边框素材；物品图标用 CSS 渐变近似，避免裁剪变形。
- 修复标题与游戏头像栏重叠。
- CUA 验证：4★ 切换、更新下拉菜单、物品统计侧栏均正常；提示统一为中文。
