---
name: rust-dependency-audit
description: Rust 依赖分析与安全审计指南，用于检查依赖必要性、重复版本、许可证、MSRV 与已知漏洞。
---

# Rust 依赖审计

## Overview

Rust 项目依赖容易积累：功能重复、版本分叉、MSRV 不匹配和许可证冲突都会影响长期维护。本 Skill 指导如何在新增依赖前做选择，以及如何定期审计现有依赖。

## 适用场景

- 新增第三方 crate 前的评估。
- 升级依赖或处理版本冲突。
- 安全漏洞、许可证与维护状态审计。
- Workspace 依赖收敛。

## 知识依据

- [Cargo 与 Workspace](../../docs/cargo-workspace.md)、[Crate 索引](../../docs/crates-index.md)
- [代码质量与调试](../../docs/code-quality.md)、[工程实践](../../docs/engineering-practices.md)
- [官方资料索引](../../docs/references-official.md)

## 新增依赖评估

1. 标准库或现有依赖是否已具备该能力。
2. crate 的用途、API 稳定性、文档完整度、维护频率与 issue 状态。
3. 版本、MSRV、features、默认特性是否引入不必要的重型依赖。
4. 许可证是否与项目兼容；是否允许商用/分发。
5. 依赖树大小：用 `cargo tree -i <crate>` 与 `cargo tree -d` 检查传递依赖与重复版本。

## 审计命令

```powershell
cargo tree -d                    # 重复版本
cargo tree -i serde              # 反向依赖
cargo outdated                   # 陈旧依赖
cargo audit                      # 已知漏洞（RustSec 数据库）
cargo deny check                 # 许可证、来源与 bans
cargo machete                    # 疑似未使用依赖
cargo check --workspace --all-targets
```

工具安装与维护状态见 [开发工具](../../docs/dev-tools.md)。

## 升级与冲突处理

- 用 `cargo update -p <crate>` 精确升级；逐项运行检查与测试。
- 版本冲突先判断能否统一到同一 semver 兼容版本。
- 临时修复可用 `[patch.crates-io]`，并记录原因与移除条件。
- Workspace 用 `[workspace.dependencies]` 集中版本，避免成员各自漂移。
- 不随意切换 Edition 或全局工具链；MSRV 变化需确认。

## 常见问题

| 现象 | 原因 | 处理 |
|---|---|---|
| `failed to select a version` | 版本要求冲突 | cargo tree 定位后统一或 patch |
| 依赖体积过大 | 默认 features 过多 | `default-features = false` + 精确 features |
| 漏洞公告 | 已知 CVE/RUSTSEC | 升级到修复版本或替换 crate |
| 许可证冲突 | 项目策略不匹配 | 用 cargo deny 配置允许/拒绝清单 |
| crate 停止维护 | 无新版本、issue 无人处理 | 找替代品或 vendoring |

## 输出

给出依赖清单与用途、审计命令与结果、升级/替换建议、风险与遗留问题。未执行的检查写明原因；不要凭印象判断安全状态。
