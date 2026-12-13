# 迁移计划与进度

> 创建：2026-12-13。目标：以 `docs/original-feature-inventory.md` 为验收基准。

## 阶段状态

| 阶段 | 内容 | 状态 |
|---|---|---|
| 1 | 分析原项目：7 项目、79 XAML、服务、数据库、资源、导航、窗口 | 完成 |
| 2 | 建立功能清单、页面清单、Placeholder 清单、架构、UI 对照 | 完成 |
| 3 | 搭建 Tauri 2 + Vue 3 + TS 工程与分层 Rust 后端 | 完成 |
| 4 | 窗口框架、导航、全局样式、页面骨架 | 完成 |
| 5 | 按页面顺序实现 UI 与交互 | 基本完成（主页面、14 记录子页、11 工具窗口结构） |
| 6 | 迁移业务功能与 SQLite 持久化 | 部分完成（设置/截图扫描/时长/备份真实，外部 API 类 Placeholder） |
| 7 | Windows 原生能力 | 部分完成（进程检测、窗口按钮；热键/托盘/注册表 Placeholder） |
| 8 | 结构化 Placeholder | 完成（所有未迁移项均有结构化页面与追踪表） |
| 9 | 构建与视觉/功能对照 | 完成（构建 + 运行态冒烟 + 官方截图对照） |
| 10 | 文档与迁移状态整理 | 基本完成 |

## 实施顺序

### A. 基础可运行骨架

1. 完成 Vite/Vue/TS 最小启动页。
2. 完成 Tauri `main.rs` / `lib.rs`，注册 commands，初始化 DB。
3. `pnpm build` 与 `cargo check` 通过。

### B. 窗口与主导航

4. 实现无边框窗口标题栏、拖拽、最小化/最大化/关闭。
5. 实现左侧 56px 导航栏、游戏图标栏、账号头像栏、背景层。
6. 实现 Vue Router 页面骨架：Launcher、GameSettings、Screenshots、Gacha、Records、SelfQuery、BeyondGacha、Settings。

### C. 首页 Launcher 视觉与交互

7. 三 Tab 公告卡、公告列表、横幅轮播、右下启动按钮、时长胶囊、启动设置浮层。
8. 设置弹窗 4 页 FlipView。
9. 游戏路径检测、游戏进程检测、启动游戏命令（真实 Rust）。

### D. 设置

10. 九组设置页面；通用设置读写 `settings` 表。
11. 文件管理：打开数据目录、备份数据库、清缓存（真实 Rust）。
12. 其他系统项以结构化 Placeholder 保留控件与说明。

### E. 截图管理

13. 扫描游戏截图目录、日期分组、网格、多选、预览、复制/打开/删除（真实 Rust/前端）。
14. 图片查看器页面。
15. 截图捕获、批量转换、文件夹管理对话框按原版结构实现；捕获与转换 Placeholder。

### F. 抽卡与时长

16. `gacha_records` 表、记录列表/卡池筛选/统计、导入导出入口。
17. 时长会话列表与统计图表；游戏进程监控命令。
18. 官方 API 同步、UIGF、云游戏、ZZZ 工具箱 Placeholder。

### G. 游戏记录

19. GameRecordPage 登录/角色/工具箱结构。
20. 14 个子页统一布局与模拟缓存数据；每个页面明确 Placeholder 状态。
21. 外部 API、Cookie 安全、BBS 桥 Placeholder。

### H. 独立窗口与高级项

22. BackgroundManager、UpdateWindow、NoticeWindow、ImageViewer、PlayTimeStats、BatchConvert 等页面/窗口。
23. 托盘、全局热键、手柄、Overlay、URL 协议按原版入口保留并 Placeholder。

### I. 验证

24. `pnpm typecheck`、`pnpm build`、`cargo check`、`pnpm tauri build`。
25. 官方截图对照首页；逐页基于 XAML 对照结构。
26. 更新 feature inventory 状态与 placeholder tracker。

## 风险与控制

- **资源缺失**：原版图片/字体来自 NuGet `Starward.Assets`。优先从 NuGet 包缓存或官方包获取并保留 MIT/第三方声明；若不可获取，用 CSS 近似并记录。
- **外部 API**：不猜测协议；没有源码或可验证接口的部分保持 Placeholder。
- **凭据**：不复制原版明文 Cookie 存储；用独立安全方案。
- **规模**：79 个 XAML 不可能一次性无偏差完成；按页面清单逐项实现并保持构建通过。
- **危险操作**：不执行 `cargo clean`、不覆盖原项目、不清理用户数据。
