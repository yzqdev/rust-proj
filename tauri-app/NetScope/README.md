# NetScope

基于 Tauri 2 的现代化 IP 网络扫描与局域网设备发现工具。Rust 负责全部网络探测逻辑，Vue 3 负责展示与交互。所有扫描数据以 Rust 后端为权威来源。

## 技术栈

- Tauri 2.13（Rust 1.100，Windows x64）
- Vue 3.5 + TypeScript 6 strict + Vite 8.4 + pnpm 12
- Tailwind CSS 4.3 + Element Plus 2.14 + Lucide Icons
- Tokio 1.54 / rusqlite 0.43（bundled SQLite）/ dns-lookup / windows crate 0.101

## 功能

### 已实现

| 功能 | 说明 |
|---|---|
| 网络接口 | Windows IP Helper API 读取网卡、IPv4/IPv6、掩码、网关、DNS、MAC、类型、状态；自动生成 CIDR |
| 目标解析 | 单 IP、多 IP、范围 `a-b`、CIDR；去重、IPv6 拒绝、上限校验、公网/大范围风险提示 |
| 主机探测 | ICMP（Windows 官方 IcmpSendEcho）、TCP Connect、ARP 邻居表、UDP 启发式、组合探测；全部带超时 |
| 设备发现 | DNS PTR 反向解析、ARP 邻居表 MAC、内置 OUI 厂商库（支持导入完整 IEEE OUI）、保守 OS 启发 |
| 扫描引擎 | Tokio 有界并发（1–512）、暂停/继续/取消、批量事件推送、速率限制、任务统计、资源回收 |
| 端口扫描 | TCP Connect；Open=连接成功，Closed=明确拒绝，Timeout=Unknown（不误判）；端口预设与范围解析 |
| 服务识别 | HTTP/SSH/FTP/SMTP/Redis/MySQL/PostgreSQL/RDP 协议 Banner/握手；响应大小与超时限制；无证据返回 Unknown |
| 结果管理 | 可配置列的数据表格（Element Plus Table + 固定高度虚拟滚动）、多列可选、搜索/筛选、右键菜单、复制、备注、收藏、详情抽屉 |
| 持久化 | SQLite：设置、扫描历史、任务、设备备注、收藏、模板；历史对比（新增/消失/信息变化） |
| 导出 | CSV / JSON / TXT / HTML，字段可选，使用后端序列化而非界面文字拼接 |
| UI/UX | 侧边栏工作台、6 个统计卡片、7 个页面、浅色/深色/跟随系统、加载/空/错误/扫描/暂停/完成/取消状态、Toast、Tooltip、快捷键、确认弹窗 |

### 安全边界

- 仅扫描用户显式输入或自动生成的网段；公网/大范围目标必须确认。
- 无 Shell 命令、无任意文件访问、无 HTTP 外发；Tauri capability 仅授予窗口基础能力与文件对话框。
- 上限：目标数 65536、并发 512、备注 2000 字符、导入文本 1MB、单次导出 100000 条。

## 目录结构

```text
src-tauri/src/
  scanner/     扫描引擎（有界并发、暂停/取消、事件）
  network/     Windows IP Helper 接口信息
  pinger/      ICMP / TCP / UDP 探测
  arp/         ARP 邻居表缓存与查询
  ports/       TCP Connect 端口扫描与端口解析
  services/    协议 Banner 服务识别
  mac_vendor/  OUI 归一化与厂商查询
  feeders/     目标解析、风险分析
  discovery/   DNS 反查与 OS 启发
  exporters/   CSV/JSON/TXT/HTML 导出
  storage/     SQLite 持久化
  commands/    Tauri Commands（仅参数校验与调度）
src/
  views/       7 个功能页面
  components/  表格、详情抽屉、配置面板、导出对话框、统计卡片
  stores/      Pinia 状态（app / scan）
  services/    Tauri invoke 与事件封装
  layouts/     应用布局
```

## 开发与构建

环境：Windows 10/11 x64，Rust 1.100 stable，Node 26.13，pnpm 12.18。Tauri CLI 未全局安装，使用项目内 `pnpm tauri`。

```powershell
cd F:\rust-proj\tauri-app\NetScope
pnpm install
pnpm typecheck          # vue-tsc --noEmit
pnpm build              # 前端构建
cd src-tauri
cargo test              # 37 项 Rust 测试
cd ..
pnpm tauri dev          # 开发运行（不会自动执行）
pnpm tauri build --bundles msi,nsis
```

本机 Cargo 镜像 `rsproxy.cn` 存在 SSL 吊销检查失败。构建使用项目本地 Cargo 主目录（`.ai-workspace/cache/cargo-home`，已 gitignore）：

```bash
CARGO_HOME='F:/rust-proj/tauri-app/NetScope/.ai-workspace/cache/cargo-home' \
CARGO_HTTP_CHECK_REVOKE=false \
CARGO_TARGET_DIR='F:/deps/cargo-target' \
pnpm tauri build --bundles msi,nsis
```

输出位置：
- `F:\deps\cargo-target\release\netscope.exe`
- `F:\deps\cargo-target\release\bundle\msi\NetScope_1.0.0_x64_en-US.msi`
- `F:\deps\cargo-target\release\bundle\nsis\NetScope_1.0.0_x64-setup.exe`

## 使用

1. 在「网络接口」确认物理网卡与自动生成的 CIDR。
2. 工作台填写目标（如 `192.168.1.0/24`），选择探测方式，配置超时/并发。
3. 点击开始扫描；可随时暂停、继续、取消。统计卡片与表格实时更新。
4. 双击设备查看详细信息；右键可复制 IP/MAC、添加备注、扫描端口。
5. 「端口扫描」页可对单个 IP 执行独立端口扫描与服务识别。
6. 「扫描历史」查看/重跑/对比历史；「设置」调整默认值与主题。

## 权限与限制

详见 [known-issues.md](known-issues.md)。核心限制：
- ARP 为系统邻居表快照，不是主动 ARP 请求；MAC 仅在邻居表存在记录时可得。
- TCP Connect 无法准确判定 Filtered；超时一律标记 Unknown。
- UDP 探测为 ICMP 不可达启发式，不作为精确存活结论。
- 服务识别为有限协议探测，端口映射不等于服务识别结果。
- OUI 内置常用前缀；完整数据库需在设置中导入。
- 未实现：主动原始 ARP 发包、漏洞扫描、口令爆破、隐蔽扫描、macOS/Linux 原生网络 API 适配。

## 设计

设计系统见 [design-system/netscope/MASTER.md](design-system/netscope/MASTER.md)（基于 ui-ux-pro-max：Minimalism & Swiss Style、蓝色数据语义、高密度仪表盘间距、低动效）。
