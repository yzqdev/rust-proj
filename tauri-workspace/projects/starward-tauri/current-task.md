# starward-tauri 当前状态

> 最后更新：2026-12-13
> 项目根目录：`F:\rust-proj\tauri-app\starward-tauri`
> 状态：进行中
> 当前目标：基于 Tauri 2 + Vue 3 对 `F:\tools\Starward` 做尽可能 1:1 的完整迁移。

## 已完成

- 原项目源码级分析完成；确认 7 个项目、79 个主应用 XAML、21 个数据库迁移、外部 API/Native/WinUI 依赖。
- 功能、页面、Placeholder、架构、迁移计划、UI 对照文档已建立。
- Tauri 2 + Vue 3 + TS 项目首版骨架已完成，含无边框窗口、导航、主页面、9 组设置入口与 Placeholder 页面。
- SQLite 独立数据目录与 commands 已实现：设置、游戏目录、时长会话、截图扫描、数据库备份、游戏进程检测。
- 复用原版 Starward.Assets 字体、游戏图标和 logo；14 个记录子页与 11 个工具窗口结构页完成。
- 运行态冒烟验收通过：首页、8 个主路由、设置页、通用设置表单均正常；独立数据库创建成功。
- 构建验证通过：`pnpm build`、`cargo check`、`pnpm tauri build --no-bundle`、`pnpm tauri build`（MSI 4.39 MiB / NSIS 3.26 MiB）。
- 项目级记忆与坑记录已初始化。

## 修改过的文件

- 新增：目标项目 `package.json`、`pnpm-workspace.yaml`、`tsconfig.json`、`vite.config.ts`、`index.html`、`.gitignore`、`src/**`、`src-tauri/**`、`docs/**`、`.ai-workspace/README.md`。
- 修改：工作区 `projects/INDEX.md`、`projects/starward-tauri/{current-task.md,MEMORY.md,known-issues.md}`、`.agents/memory/worklog.md`。
- 删除：无。原 `F:\tools\Starward` 未修改。

## 当前问题

- 官方截图只覆盖首页，其他页面按 XAML/ViewModel 对照，没有原版逐页截图。
- 外部 API、安装引擎、更新、凭据安全、全局热键、手柄、截图捕获、系统托盘等仍为结构化 Placeholder。
- 安装包未在干净 Windows 环境安装验证。
- CUA 按名称绑定曾误启动系统已安装的原版 Starward（进程未被本任务关闭）。

## 下一步计划

1. 运行新项目做首页与各页面视觉/交互冒烟验收，修复运行态问题。
2. 继续迁移设置表单、截图查看器、抽卡统计与时长图表；逐页替换 Placeholder。
3. 研究并安装 `Starward.Assets` NuGet 包中的可用图片/字体资源，补充许可声明。
4. 实现 Windows 托盘、全局热键、URL 协议与游戏路径检测/启动。
5. 按 `docs/original-feature-inventory.md` 更新状态并持续构建验证。

## 重要技术决策

- 原项目 `F:\tools\Starward` 只读，禁止修改；新代码仅写入 `F:\rust-proj\tauri-app\starward-tauri`。
- 使用 Tauri 2、Vue 3、TypeScript、Vite、pnpm、Pinia、Vue Router、SQLite。
- 本地 Tauri CLI 未全局安装，使用项目内 `pnpm tauri`。
- 用户数据使用独立目录，不覆盖原版 Starward 数据。

## 恢复说明

新会话读取本文件 + 工作区 `projects/INDEX.md` + 根/项目 `known-issues.md` 与 `MEMORY.md`，核对实际路径和 git status 后从「下一步计划」继续。
