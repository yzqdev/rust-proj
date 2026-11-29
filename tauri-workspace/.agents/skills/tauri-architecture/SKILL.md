---
name: tauri-architecture
description: Tauri 桌面应用架构设计：分层、模块化、Repository/Service/DTO、依赖注入、事件驱动、前后端职责划分与项目目录组织。当需要从零设计项目结构、重构臃肿的 lib.rs、拆分命令/服务/数据访问或规划大型项目时使用。
---

# 应用架构设计

## Overview

Tauri 项目常见的失败模式不是"不会用 API"，而是所有逻辑都堆在 `lib.rs` 和几个 Vue 组件里：命令直接写 SQL、前端直接拼路径、状态全放一个全局锁。应用能跑，但加第二个功能就开始互相牵连。

架构的目标是让变化有边界：新增一个业务域时，知道代码放哪；修改数据库时，不影响 UI；换前端框架时，后端接口仍稳定。

## 分层

```text
前端（视图 / 状态 / API 封装）
        │  invoke / event
命令层（commands）        参数校验、DTO 转换、调用 service
        │
服务层（services）        业务规则、事务边界、跨 repository 编排
        │
数据层（repositories）    SQL、文件、外部 API
        │
基础设施（db / fs / http / platform）
```

职责：

| 层 | 做 | 不做 |
|---|---|---|
| commands | 接收参数、调用 service、返回 DTO、映射错误 | 写 SQL、拼业务规则 |
| services | 业务规则、事务、调用多个 repository | 依赖 Tauri 窗口/事件细节 |
| repositories | 数据读写、查询映射 | 业务判断、权限校验 |
| models | DTO、实体、错误类型 | 副作用 |
| platform | Windows/macOS/Linux 差异实现 | 业务逻辑 |

## 目录结构（中小型项目）

```text
src-tauri/src/
├── lib.rs                 # Builder、插件、命令注册
├── main.rs
├── error.rs               # AppError + Serialize
├── state.rs               # AppState
├── commands/
│   ├── mod.rs
│   ├── notes.rs
│   └── settings.rs
├── services/
│   ├── mod.rs
│   ├── note_service.rs
│   └── settings_service.rs
├── repositories/
│   ├── mod.rs
│   ├── note_repository.rs
│   └── settings_repository.rs
├── models/
│   ├── mod.rs
│   ├── note.rs
│   └── settings.rs
├── db/
│   ├── mod.rs
│   └── migrations.rs
└── platform/
    ├── mod.rs
    ├── windows.rs
    └── other.rs
```

前端：

```text
src/
├── api/                   # 按业务域封装 invoke
├── stores/                # Pinia / Zustand
├── composables/           # Vue 组合式函数
├── components/            # 通用组件
├── views/                 # 页面
├── layouts/               # 外壳、标题栏
├── router/
├── styles/
└── main.ts
```

## 命令与服务的边界

命令：

```rust
#[tauri::command]
pub async fn create_note(
    state: tauri::State<'_, AppState>,
    input: CreateNoteInput,
) -> Result<NoteDto, AppError> {
    let note = note_service::create(&state.pool, input).await?;
    Ok(NoteDto::from(note))
}
```

服务：

```rust
pub async fn create(pool: &SqlitePool, input: CreateNoteInput) -> Result<Note, AppError> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err(AppError::Invalid("标题不能为空".into()));
    }
    let note = Note::new(title, input.content);
    note_repository::insert(pool, &note).await?;
    Ok(note)
}
```

这样命令可以替换（例如加一个 HTTP 接口复用 service），service 也可以在测试中直接调用，不需要启动 Tauri。

## 状态设计

- 应用级不可变依赖（连接池、HTTP client、配置）放 `AppState`。
- 需要可变的小状态可以用 `Mutex`/`RwLock`，但不要把所有状态塞进一个锁。
- 业务状态尽量落数据库或文件，进程内状态只是缓存。
- 多窗口共享状态以 Rust 为准，前端通过命令读取 + 事件同步。

## 依赖注入

Rust 没有框架级 DI，Tauri 的方式是：

1. 启动时构造依赖（pool、client、config）。
2. `app.manage(...)` 注册。
3. 命令通过 `State<T>` 获取。
4. service/repository 以参数形式接收依赖，保持可测试。

```rust
pub struct AppState {
    pub pool: SqlitePool,
    pub http: reqwest::Client,
    pub config: AppConfig,
}
```

不要在 service 内部用全局 `static` 或 `lazy_static` 取数据库；那会让测试与多实例变困难。

## 事件驱动

适合：

- 后台任务进度、状态变更通知。
- 多窗口同步。
- 解耦"谁触发"和"谁关心"。

不适合：

- 需要返回值或强顺序的业务调用（用命令）。
- 关键状态变更的唯一通路（事件可能丢失，数据库/状态才是事实）。

## 前后端职责

| 逻辑 | 位置 | 原因 |
|---|---|---|
| 表单校验（即时反馈） | 前端 | 用户体验 |
| 业务规则校验 | 后端 | 前端可绕过 |
| 数据查询/事务 | 后端 | 一致性与安全 |
| 权限判断 | 后端 + ACL | 前端判断只用于 UI |
| 路由/展示状态 | 前端 | 与系统无关 |
| 文件/系统操作 | 后端 | 需要权限与原生能力 |

## 大型项目扩展

当业务域增多时：

- 按业务域拆分模块（`notes/`、`billing/`、`sync/`），每域内含 command/service/repository/model。
- 插件化：把可选能力做成独立 crate 或 Tauri 插件，按功能启用。
- 前后端接口版本化：命令名与 DTO 变更要有兼容策略。
- 引入 use-case 层（应用服务）编排多个 domain service。
- 需要多端（移动/Web）时，把核心业务放在独立 crate，Tauri 只做适配层。

## 要避免的模式

| 反模式 | 后果 | 替代 |
|---|---|---|
| 所有命令写在 lib.rs | 文件巨大、冲突频繁 | 按业务域分 `commands/` |
| 命令里直接写 SQL | 无法复用、测试困难 | repository + service |
| 一个全局 `Mutex<AppState>` | 所有请求串行 | 拆分状态、用连接池/读写锁 |
| 前端承担复杂业务 | 多窗口不一致、可绕过 | 业务下沉到 Rust |
| 每个操作一个细碎命令 | IPC 膨胀、调用链复杂 | 按用例聚合命令 |
| 前后端共享数据库实体 | 改表即破坏前端 | DTO 隔离 |
| 事件当作可靠消息 | 丢事件导致状态错乱 | 命令拉取 + 事件增量 |

## References

- 完整目录骨架、代码示例、测试边界：`references/project-layout.md`
- 命令与状态：`../tauri-command/SKILL.md`
- IPC 设计：`../tauri-ipc/SKILL.md`
- 数据库分层：`../tauri-database/SKILL.md`
