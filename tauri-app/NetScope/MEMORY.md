# NetScope 项目长期记忆

> 本文记录架构决策与后续开发注意事项，不记录一次性任务状态。

## 架构决策

- **Rust 为权威数据源**：扫描状态、设备列表、统计全部由后端持有；前端只做展示与事件合并，不自行派生扫描结果。
- **事件节流**：`scan:host-discovered` 每 160ms 批量推送，`scan:statistics` 每 16 台推送，避免 UI 过载。
- **有界并发**：`Semaphore` 限制 1–512；主循环 acquire 后才生成任务，天然背压。暂停时已派发任务停在同一 semaphore permit 上。
- **状态语义**：
  - HostStatus Up/Down/Unknown；Down 仅表示探测无响应，不等于不存在。
  - PortState Open=连接成功，Closed=明确拒绝，Unknown=超时/不可判定，Filtered 暂不产生。
  - ProbeStatus Confirmed/Unknown/Unsupported，前端需展示"未获取"而非空。
- **持久化**：SQLite WAL，数据目录 `%APPDATA%\NetScope\netscope.db`（非 Windows 用 XDG_DATA_HOME）。
- **安全**：Tauri capability 不开 shell / fs / http；文件读取通过后端命令且限制 1MB；导出通过后端命令限制 100000 条。

## 版本基线（2026-12-10 实测）

- Tauri crate/CLI 2.13.0；tauri-build 2.8.0；tauri-plugin-dialog 2.9.0。
- Rust 1.100.0；Node 26.13.0；pnpm 12.18.0；Vite 8.4.2；Vue 3.5.47；Tailwind 4.3.5；Element Plus 2.14.9；lucide-vue-next 0.577.0。
- windows crate 0.101.0（Edition 2024）。

## 构建注意

- Cargo 使用项目本地 `.ai-workspace/cache/cargo-home` 避免全局 rsproxy SSL 问题；`CARGO_TARGET_DIR=F:/deps/cargo-target` 为共享构建目录。
- 未安装全局 Tauri CLI，一律 `pnpm tauri`。
- 禁止 `cargo clean`。

## 后续开发顺序建议

1. 主动 ARP（需 Npcap 或 WinPcap 授权与管理员提示）。
2. 完整 OUI 数据库随包分发或自动更新机制。
3. macOS/Linux 原生接口信息（用 `libc` / `getifaddrs`）。
4. 设备分组与更丰富的历史对比字段。
5. 服务识别协议扩展（TLS ALPN、RDP 完整握手）。
