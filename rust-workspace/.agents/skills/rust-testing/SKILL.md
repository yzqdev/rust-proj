---
name: rust-testing
description: Rust 测试与质量保障指南，用于单元测试、集成测试、mock、属性测试与 benchmark。
---

# Rust 测试与质量保障

## Overview

Rust 测试体系从内建 `#[test]` 延伸到属性测试、快照测试与 benchmark。本 Skill 指导如何为不同层次的代码选择测试方式，并保持测试稳定、可重复。

## 适用场景

- 为新逻辑补充测试。
- 设计测试分层与 mock 策略。
- 排查测试不稳定、异步测试卡住或覆盖不足。

## 知识依据

- [测试](../../docs/testing.md)、[代码质量与调试](../../docs/code-quality.md)
- [错误处理](../../docs/error-handling.md)、[Tokio](../../docs/tokio.md)
- [性能分析](../../docs/performance-profiling.md)

## 测试分层

1. **单元测试**：`#[cfg(test)]` 模块，覆盖纯函数、边界条件与私有逻辑。
2. **集成测试**：`tests/` 目录，通过公开 API 验证模块组合。
3. **文档测试**：doc comment 中的示例，保证文档与 API 同步。
4. **契约/接口测试**：HTTP handler、数据库访问等通过 fake/mock 隔离外部依赖。
5. **属性/模糊测试**：proptest、cargo-fuzz 验证不变量。
6. **快照与编译测试**：insta、trybuild 适合输出/API 稳定性。

## 工作方式

1. 先确定行为契约：输入、输出、边界与错误情况。
2. 选择测试层次：逻辑用单元测试，跨模块用集成测试，外部 IO 用 mock/fake。
3. 消除外部不确定性：注入时钟、随机源、网络客户端；使用临时目录。
4. 异步测试用 `#[tokio::test]`；避免测试依赖顺序或共享全局状态。
5. 运行：`cargo test`；大型项目用 `cargo nextest run`；性能基准用 criterion。
6. 对失败测试先复现再修；不要通过放宽断言掩盖问题。

## 约定

- 测试名表达行为：`rejects_empty_email`。
- 需要输出时用 `cargo test -- --nocapture`。
- mock 通过 trait 抽象注入；避免过度 mock 内部实现细节。
- 基准测试用 release 构建，并固定环境。

## 常见坑

| 现象 | 原因 | 修复 |
|---|---|---|
| 测试互相影响 | 共享全局状态/文件 | 隔离状态、临时目录 |
| 异步测试卡住 | 没有异步测试 Runtime | `#[tokio::test]` |
| 文档测试失败 | 示例未更新 | 同步 doc comment |
| 测试依赖网络 | 外部服务不可用 | fake/mock 或本地测试容器 |
| 覆盖率虚高 | 只测调用不测断言 | 加强行为断言 |

## 输出

说明新增/修改的测试、覆盖的行为、运行命令与真实结果；未执行的测试写明原因。
