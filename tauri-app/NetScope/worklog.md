# NetScope 工作日志

## 2026-12-10 NetScope 初始完整实现

**目标**：在 `F:\rust-proj\tauri-app\NetScope` 创建可用的 Tauri 2 网络扫描桌面应用（Phase 1–8）。

### 完成内容

- Phase 1：Tauri 2.13 + Vue 3.5 + TS strict + Vite 8 + pnpm 12 + Tailwind 4 + Element Plus + Lucide 图标；最小 capabilities。
- Phase 2：Windows IP Helper 接口信息；IP/CIDR/范围解析；ICMP/TCP/ARP/UDP 探测。
- Phase 3：有界并发扫描引擎、暂停/继续/取消、Tauri Events 批量推送、统计。
- Phase 4：DNS PTR、MAC/OUI、OS 保守启发、设备详情。
- Phase 5：TCP 端口扫描、端口预设/解析、协议服务识别。
- Phase 6：SQLite 历史/设置/备注/收藏/模板/对比、CSV/JSON/TXT/HTML 导出。
- Phase 7：7 个页面完整 UI、主题、统计卡片、虚拟滚动表格、右键菜单、Toast、快捷键、风险确认。
- Phase 8：37 项 Rust 测试通过；vue-tsc 通过；前端构建通过；MSI + NSIS 安装包构建成功。

### 文件变更清单

**新增（Rust）**：`src-tauri/src/{error,models}.rs`，`src-tauri/src/{feeders,network,pinger,arp,ports,services,mac_vendor,discovery,scanner,storage,exporters,commands}/mod.rs`。
**修改（Rust）**：`Cargo.toml`（依赖/features）、`lib.rs`（模块、插件、日志、命令注册）、`main.rs`（crate 名）、`tauri.conf.json`（产品名/窗口/CSP/bundle）、`capabilities/default.json`（最小权限）。
**新增（前端）**：`src/types/index.ts`、`src/services/tauri.ts`、`src/stores/{app,scan}.ts`、`src/router/index.ts`、`src/styles/main.css`、`src/layouts/AppLayout.vue`、`src/components/{StatCard,DeviceTable,DeviceDetailDrawer,ExportDialog,ScanConfigPanel}.vue`、`src/views/{Workbench,Devices,Ports,Interfaces,History,Favorites,Settings}View.vue`。
**修改（前端）**：`package.json`、`vite.config.ts`、`tsconfig.json`、`main.ts`、`App.vue`、`.gitignore`。
**新增（文档）**：`README.md`、`MEMORY.md`、`known-issues.md`、`.ai-workspace/README.md`、`design-system/netscope/MASTER.md`（ui-ux-pro-max 生成）。
**删除**：脚手架临时目录 `NetScope-scaffold`；一次性 `.cargo/config.toml` 尝试配置；前端 fs 插件（改由后端命令读文件）。

### 重要方法/符号

- Rust：`ScanManager::{start,pause,resume,cancel,get_devices,get_statistics}`、`run_scan`、`scan_single`、`parse_targets`、`analyze_target`、`scan_port`、`detect_service`、`Database::{save_scan,compare_history,...}`、`exporters::export`。
- 前端：`api` 封装、`listenScanEvents`、`useScanStore::{start,pause,resume,cancel,refresh,runPortScan}`。

### 验证结果

- `cargo check --all-targets`：无错误、无警告。
- `cargo test`：37 passed（IP 解析 9、扫描/端口 5、服务 5、存储 4、导出 3、MAC 3、OS 3、ARP 2、其他）。
- `pnpm typecheck`（vue-tsc --noEmit）：通过。
- `pnpm build`：通过。
- `pnpm tauri build --bundles msi,nsis`：成功，产物 `NetScope_1.0.0_x64_en-US.msi` 与 `NetScope_1.0.0_x64-setup.exe`。
- 未启动应用（按约束不自动启动）。

### 遗留问题

见 `known-issues.md`：主动 ARP 发包、完整 OUI 数据库、Filtered 精确判定、Linux/macOS 原生适配、设备分组。

## 2026-12-10 — NetScope 启动验证与运行时 bug 修复

- 任务目标：用户要求启动应用并检查实际运行效果。
- 完成内容：启动 Release 应用，通过 Computer Use 逐页验证；对 127.0.0.1 执行 ICMP 扫描与端口扫描；发现并修复两个运行时 bug。
- 文件变更：修改 `src/services/tauri.ts`（Tauri 命令参数改 camelCase）、`src/components/DeviceTable.vue`（TableV2 → el-table）、`README.md` 与 `known-issues.md`（记录验证结果与 bug）。重新生成 MSI/NSIS 安装包。
- 重要方法：`api.analyzeTarget` 参数 `maxTargets`、`api.scanPorts` 参数 `timeoutMs/serviceDetection`；DeviceTable 改用 el-table slots。
- 验证结果：localhost 扫描在线（yzq-pc、5ms、TTL 128）；端口 135/3306/3389 为 Open 且响应 0.4–12.9ms；80/443/8080 因防火墙丢包为 Unknown；表格、详情抽屉、统计卡片、Toast、快捷键全部正常。前端 typecheck 通过；MSI/NSIS 重建成功。
- 遗留问题：服务识别对 MySQL/RDP 等无明文 Banner 的协议仍返回 Unknown（保守策略，未做完整握手）；端口扫描为串行，多端口耗时线性增长。
