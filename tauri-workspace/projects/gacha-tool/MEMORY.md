# gacha-tool 项目长期知识（MEMORY.md）

> 更新规则：查重更新，不重复添加；对话中产生长期知识时即写入（见 `.agents/commands/session-handoff.md`）。工作区通用知识写根 `.agents/memory/MEMORY.md`，不混入本文件。

## 数据与凭证兼容约定

- 数据根目录固定 `文档\GachaTool`（Known Folder，本机实际为 `D:\Documents\GachaTool`），与 Electron / Wails 版共用：config.toml、wave_gacha.db、GachaRecords/*.json、GachaLinks/*.json、window-state.json 直接沿用。
- 异环凭证沿用 Chromium os_crypt 格式（`v10` + nonce + AES-256-GCM，key 在 `%APPDATA%\GachaTool\Local State` 的 os_crypt.encrypted_key），Electron 版与 Tauri 版写入的凭证互相可读。
- 前端 IPC 契约（通道名、事件名、JSON 字段名）与 Electron/Wails 版逐字段一致；改前端字段名前先对照 `src/shared/types/ipc.ts` 与 Rust 侧 serde rename。

## 架构约定

- 业务逻辑放 `src-tauri/src/services/`（与 Go services 逐文件对应）；`ipc.rs` 是唯一 IPC 入口，新功能 = 在 dispatch 加通道 + 前端加契约，不新增命令签名。
- 修改前端 UI 时保持与原项目视觉一致；交互行为对齐 Electron 版（如关闭→最小化到托盘由 `Config_MinimizeToTray` 控制）。
