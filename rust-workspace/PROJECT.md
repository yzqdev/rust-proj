# Rust AI 开发工作区总览

本工作区是 Rust 技术知识库与 AI 开发辅助体系，服务于 Rust 项目的学习、开发、调试、维护、重构、性能优化与跨平台开发。它不绑定某个业务 Crate，而是为 AI Agent 提供一套可检索、可验证、可执行的 Rust 开发上下文。

## 核心知识入口

- 文档总入口：[README.md](README.md)
- 版本与维护记录：[VERSION.md](VERSION.md)
- AI Skills 索引：[.agents/skills/INDEX.md](.agents/skills/INDEX.md)
- 官方资料索引：[references-official.md](.agents/docs/references-official.md)

## 主要能力

1. Rust 语言与标准库：语法、所有权与生命周期、错误处理、高级类型、集合、IO、时间、并发、常用模块。
2. 工具链与工程化：rustup、Cargo 命令、Workspace、features、构建脚本、profile、CI/CD。
3. 异步与并发：Future 模型、Tokio 全生态、同步/异步并发边界、并行计算。
4. 应用开发：Web 后端、数据库、配置、CLI、日志、系统编程、Windows 开发。
5. 互操作与跨平台：FFI、C/C++/Python/Java/C#/Node.js 互操作、WASM、桌面应用、交叉编译。
6. 质量保障：测试、调试、静态检查、性能分析、Unsafe 审查、依赖审计。

## 环境基线

本机实测：Rust 1.99.1 stable（x86_64-pc-windows-msvc），cargo 1.99.1，已安装 `wasm32-unknown-unknown`；PowerShell 7.6.9（入口 `pwsh`）。详细环境以 [.agents/docs/environment.md](.agents/docs/environment.md) 为准，命令示例使用 `pwsh`，同时给出 Linux/macOS 等价方式。
