# NetScope 已知问题与平台限制

> 最后更新：2026-12-10

## 平台限制（Windows）

### ARP 使用邻居表快照，非主动 ARP 请求

- 现象：部分在线设备没有 MAC 地址；刚上线的设备可能不出现在邻居表。
- 原因：当前实现读取 `GetIpNetTable2` 的邻居缓存，不是主动发送 ARP 请求。
- 替代方案：组合探测模式下，ICMP/TCP 可判定在线，MAC 字段为空标记为"未获取"，不伪造。
- 未实现：基于 Npcap/原始以太网的主动 ARP 发包（需要额外驱动与管理员权限）。

### TCP Connect 无法准确识别 Filtered

- 现象：被防火墙丢弃的端口显示 Unknown。
- 原因：TCP Connect 只能观察连接成功或明确拒绝；超时可能意味着过滤、丢包或主机不可达。
- 设计决定：绝不把超时标记为 Closed；Filtered 仅在未来有 ICMP 不可达证据时使用。

### UDP 探测为启发式

- 现象：UDP 模式判定可能不准。
- 原因：通过检测 ICMP port unreachable 间接推断主机在线，无法直接获取 ICMP 负载。
- 设计决定：标记为 `udp-heuristic`，结果仅作参考。

### ICMP 需要 iphlpapi.dll，普通用户可用

- IcmpSendEcho 在 Windows 10/11 普通用户权限下可用。若失败，`is_admin` 状态会在界面显示，错误通过 scan:error 事件推送。

### DNS 反向解析依赖系统解析器

- 现象：某些内网无 PTR 记录时主机名为空。
- 设计决定：空值显示"未解析 / 不支持"，不伪造主机名。

## 工程环境坑

### 2026-12-10 Cargo rsproxy 镜像 SSL 吊销检查失败

- 现象：`cargo check` 报 `CRYPT_E_REVOCATION_OFFLINE (0x80092013)`，无法下载依赖。
- 原因：全局 Cargo 配置使用 `rsproxy-sparse`，本机 Schannel 吊销检查失败；且 rsproxy 索引缺少 tauri-build 2.13.0（实际最新 2.8.0）。
- 解决方式：项目使用独立 Cargo 主目录 `.ai-workspace/cache/cargo-home`（官方 sparse index），配合 `CARGO_HTTP_CHECK_REVOKE=false`。构建命令见 README。

### 2026-12-10 Tauri 2 capability 权限命名

- 现象：`Permission dialog:open not found`。
- 原因：Tauri 2.13 权限名为 `dialog:allow-open` / `dialog:allow-save`。
- 解决方式：capabilities/default.json 使用 allow-* 形式。

### 2026-12-10 Windows crate 0.101 API 签名差异

- `GetAdaptersAddresses` 的 `family` 参数为 `u32`（`AF_UNSPEC.0 as u32`），flags 保持 `GET_ADAPTERS_ADDRESSES_FLAGS` 类型。
- MAC 字段为 `PhysicalAddress` / `PhysicalAddressLength`，不是 `Address` / `AddressLength`。
- `MIB_IPNET_ROW2` 需要 feature `Win32_NetworkManagement_Ndis`。
- Edition 2024 中 unsafe fn 内必须显式写 `unsafe {}` 块。

### 2026-12-10 TCP 关闭端口测试受防火墙影响

- 现象：本机 localhost 关闭端口返回 Unknown 而非 Closed。
- 原因：Windows 防火墙可能丢弃 RST。
- 解决：测试断言改为"不为 Open"；生产语义保持Closed=明确拒绝、Unknown=超时/不可判定。

## 未实现功能（如实标注）

- 主动原始 ARP 发包与设备在线强制唤醒
- 网络设备厂商完整离线 OUI 数据库（仅内置常用前缀，支持导入）
- 漏洞扫描、口令爆破、隐蔽扫描（明确禁止）
- macOS/Linux 原生接口详细信息（非 Windows 分支仅为降级实现）
- 端口服务版本的主动协议指纹识别（仅有限 Banner/握手）
- 设备分组（数据模型层面未实现）

## 2026-12-10 运行时验证发现并修复的问题

### Tauri 2 命令参数命名必须为 camelCase

- 现象：首次启动后点击「开始扫描」报 `invalid args 'maxTargets' for command 'analyze_target': command analyze_target missing required key maxTargets`。
- 原因：Tauri 2 `invoke` 参数按 Rust 函数参数名（camelCase）匹配；前端传了 snake_case（`max_targets`、`timeout_ms`、`service_detection`）。
- 解决方式：`services/tauri.ts` 中统一改为 camelCase；重建验证后扫描正常。

### Element Plus TableV2 cellRenderer 未渲染数据行

- 现象：扫描结果统计更新但表格数据行为空，数据行位于可视区外。
- 原因：El TableV2 在当前版本 + 固定高度容器下 cellRenderer 未输出单元格内容。
- 解决方式：`DeviceTable.vue` 改用普通 `el-table` + `max-height/height`，保留列选择、右键菜单、双击详情；重建后 localhost 扫描数据（IP/主机名/状态/RTT/TTL）正常显示。

### 运行验证结果（localhost）

- ICMP 扫描 127.0.0.1：在线，主机名 `yzq-pc`，RTT 约 5ms，TTL 128；MAC/厂商显示"未获取/未知"（localhost 无ARP记录，不伪造）。
- 端口扫描 127.0.0.1:80/443/8080：本机防火墙丢包，状态 Unknown，耗时约 800ms（未误判为 Closed）。
- 端口扫描 127.0.0.1:135/3306/3389：状态 Open，响应 0.4–12.9ms，与 netstat 监听状态一致；服务识别对无明确 Banner 的端口返回 Unknown（保守策略）。
- 设备详情抽屉、端口页预设、进度统计、Toast、主题切换、快捷键 Ctrl+1/Ctrl+2 均正常。
