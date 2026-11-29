# gacha-tool 当前状态

> 最后更新：2026-11-28 18:36
> 项目根目录：`F:\rust-proj\tauri-app\gacha-tool`
> 状态：进行中
> 当前目标：收尾验证联网功能（真实凭据），随后接入签名与发布流水线

## 已完成

- 由 `gacha-wails3`（Go + Wails 3）完整移植为 Tauri 2 + Vue 3（Rust 后端 ~4200 行，79/79 IPC 通道一致，详见 `.agents/memory/worklog.md` 2026-11-28 条目）。
- 鸣潮抽卡（日志解析/拉取/WWGF/统计/欧非分析）、异环塔吉多协议、库街区签到与资讯、桌面集成（无边框窗口/托盘/单实例/开机启动/gacha-local 协议/窗口状态）全部迁移。
- 构建验证：cargo check 0 错误 0 警告；vue-tsc + vite 通过；NSIS 安装包 `GachaTool_1.0.0_x64-setup.exe`（3.25 MiB）产出。
- 标题栏拖拽修复并实测（`core:window:allow-start-dragging` 权限 + mousedown 直触 startDragging）。
- 数据兼容实测通过：直接读取用户既有 `D:\Documents\GachaTool\wave_gacha.db`（UID 103876395 / 1453 抽）。

## 修改过的文件

- 本项目整体为 2026-11-28 由 `tauri-app/tauri-demo` 重命名并改造，全部变更清单见 `.agents/memory/worklog.md` 2026-11-28 各条目（gacha-tool + package.json + TitleBar + capabilities）。

## 当前问题

- 暂无阻塞问题。

## 下一步计划

1. 用真实凭据实测联网链路：库街区签到、异环短信登录/刷新、更新检查下载（协议代码已逐行等价移植，未实测）。
2. 实测 gacha-local 协议图片在首页的实际加载效果。
3. 接入签名与自动更新发布流水线（当前与原版一致：下载安装包手动运行）。
4. 多显示器/DPI 极端缩放场景下验证窗口位置恢复（物理像素口径）。

## 重要技术决策

- IPC 采用单命令 `ipc_invoke(channel, payload)` 镜像 Go 调度器，前端契约与 Electron/Wails 版完全一致（通道名、事件名、字段名均不变）。
- 应用标识 `com.gachatool.app`（原 Wails UniqueID `com.gachatool.wails`，两者单实例互不冲突）。
- 异环凭证加密沿用 Chromium os_crypt（v10 + AES-256-GCM + DPAPI），与 Electron 版凭证互相可读。
- 数据根目录固定 `文档/GachaTool`，与 Electron/Wails 版共用（config.toml / wave_gacha.db / window-state.json 直接沿用）。

## 恢复说明

新 Session 读本文件 + 根与项目的 `known-issues.md` / `MEMORY.md`，核对实际路径与 git status 后从「下一步计划」继续。
