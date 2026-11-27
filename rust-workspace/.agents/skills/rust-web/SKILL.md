---
name: rust-web
description: Rust Web 后端开发指南，用于 Axum+Tokio 服务、路由状态、中间件、认证与工程实践。
---

# Rust Web 后端开发

## Overview

Rust Web 生态以 Axum + Tokio 为主线，强调类型安全的提取器、显式的共享状态和 tower 中间件。本 Skill 描述 Web 服务的整体组织方式，详细 API 见对应 docs。

## 适用场景

- 新建或扩展 HTTP API 服务。
- 设计路由、状态、错误处理与中间件。
- 接入数据库、认证、OpenAPI、限流与优雅关闭。

## 知识依据

- [Web 框架](../../docs/web-frameworks.md)、[Web 基础](../../docs/web-fundamentals.md)
- [Web 工程实践](../../docs/web-engineering.md)、[Web Crate](../../docs/web-crates.md)
- [Tokio](../../docs/tokio.md)、[数据库 Crate](../../docs/crates-database.md)、[架构设计](../../docs/architecture.md)

## 工作方式

1. 确认技术栈：Axum + Tokio 为默认主线；其他框架按项目现状选择。
2. 设计应用状态：连接池、配置、外部客户端集中在 `AppState`，通过 `State<Arc<AppState>>` 注入。
3. 组织路由：按资源划分模块；提取器处理参数与鉴权；handler 保持轻量，调用 application service。
4. 统一错误：领域错误转换为 HTTP 状态与统一响应结构；不直接暴露内部错误。
5. 中间件：用 tower/tower-http 处理 trace、CORS、静态文件、压缩、超时。
6. 工程能力：认证、限流、校验、OpenAPI、健康检查、优雅关闭按项目需要逐步加入。
7. 验证：`cargo check`、`cargo test`、集成测试（HTTP 层）、必要时手动冒烟。

## 设计要点

- handler 不承载复杂业务逻辑；Service/Use Case 编排流程，Repository 隔离持久化。
- 数据库事务边界放在 application 层，不在 handler 中散落。
- 认证与授权分离：认证确认身份，RBAC/策略确认权限。
- 密码哈希用 argon2/bcrypt；JWT 注意过期、刷新与密钥管理。
- 避免在生产环境使用开发服务器；监听地址与 TLS 由配置决定。
- 优雅关闭用 `axum::serve(...).with_graceful_shutdown(...)` 配合信号。

## 常见问题

| 现象 | 原因 | 处理 |
|---|---|---|
| State 类型不满足 Clone/Send | 状态设计错误 | 用 `Arc<AppState>` |
| 提取器冲突 | body 只能被消费一次 | 调整参数顺序或使用 `Bytes` |
| 错误响应不统一 | handler 直接返回不同结构 | 定义 AppError + IntoResponse |
| 连接池耗尽 | 并发过高或事务未释放 | 限制并发、检查事务范围 |
| 优雅关闭无效 | 未接入信号或任务未退出 | 注册 shutdown signal 并 abort 后台任务 |

## 输出与安全

说明路由与状态结构、错误响应格式、认证授权方式、数据库与中间件选择、验证结果。不要自动启动长期运行服务；示例只给启动命令与测试方式。
