# GachaTool（Tauri 版）

鸣潮抽卡记录管理与统计分析桌面工具。由 `gacha-wails3`（Go + Wails 3，其前身为 Electron 版 WaveTools）完整移植为 **Rust + Tauri 2 + Vue 3**。

## 功能

- **鸣潮抽卡记录**：从游戏日志解析抽卡链接（XOR 解码）、拉取合并记录（可取消/强制覆盖）、本地 JSON + SQLite 双存储、WWGF v0.1b 导入导出（支持拖放导入）、七类卡池统计与欧非分析、CSV 导出、记录增删改查
- **异环（塔吉多接口）**：短信验证码登录（四组协议变体）、token 轮换与 DPAPI 加密存储（与 Electron safeStorage 兼容）、官方约 180 天滚动明细 + 本地全量历史合并、seed 历史导入、记录管理与 CSV 导出
- **库街区**：每日签到（encourage + user/signIn）、首页资讯/轮播图（带本地缓存）
- **桌面集成**：无边框自绘标题栏、系统托盘（显示/隐藏/退出）、单实例、关闭最小化到托盘、窗口状态记忆、文件拖放、开机启动（注册表）、gacha-local 自定义资源协议
- **通用**：亮/暗/跟随系统主题、SQLite 演示库、日志查看、数据库备份/还原/完整性检查、全量数据备份恢复（zip）、GitHub Release 更新检查与下载

## 技术栈

| 层 | 技术 |
|---|---|
| 桌面框架 | Tauri 2（tray-icon / dialog / clipboard-manager / opener / single-instance 插件） |
| 后端 | Rust（rusqlite、reqwest、tokio、aes/aes-gcm、DPAPI via windows crate、winreg） |
| 前端 | Vue 3 + TypeScript + Element Plus + ECharts + Pinia + Tailwind CSS 4 + Vite |

前端与 Electron/Wails 版共用同一套 Vue 代码，仅 IPC 适配层（`src/services/api.ts`）按框架替换；IPC 通道名、事件名、数据结构与原版完全一致。

## 数据兼容

数据根目录：`文档/GachaTool`（与 Electron/Wails 版一致）。config.toml、wave_gacha.db、GachaRecords/*.json、GachaLinks/*.json、window-state.json、Tajiduo 旧 JSON（自动迁移进 SQLite）均直接沿用；异环凭证加密沿用 Chromium os_crypt（v10 + DPAPI）格式，与 Electron 版凭证互相可读。

## 常用命令

```bash
pnpm install          # 安装前端依赖
pnpm tauri dev        # 开发运行（vite 127.0.0.1:9245）
pnpm build            # 仅前端构建（vue-tsc + vite）
pnpm tauri build      # 正式构建 + NSIS 安装包
pnpm tauri:unpacked   # 构建但不打包
```

## 目录说明

```text
src/                     # Vue 前端（自 gacha-wails3 迁移，未改业务代码）
src/services/api.ts      # IPC 适配层（Tauri invoke/listen 实现）
src-tauri/
  src/lib.rs             # 应用装配：窗口/托盘/单实例/协议/事件接线
  src/ipc.rs             # ipc_invoke 通道调度器（对应 Go ipc.go）
  src/services/          # 业务层（与 Go services 逐文件对应）
  src/services/tajiduo/  # 异环协议适配/加密/归一化/编排/凭证存储
  resources/             # 内置首页背景图、应用图标
```

Cargo target 由用户级 `CARGO_TARGET_DIR=F:/deps/cargo-target` 统一共享。
