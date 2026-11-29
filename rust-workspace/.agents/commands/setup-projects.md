# Command：setup-projects（初始化/维护多项目记忆结构）

在共用工作区需要按项目隔离记忆时手动触发，建立根目录 `projects/` 结构并接好 AI 读取路径。
平时不需要执行；只在“开始用多项目管理”或“新增/维护项目记忆”时运行。

## 触发条件

- 用户明确要求初始化多项目结构（如 `/setup-projects`、"建 projects 结构"）。
- 新对话给出未登记的绝对路径，需要初始化该项目记忆。
- 需要补全/修复 `projects/` 与根 `.agents/memory/MEMORY.md` 的指针。

不触发：单项目对话、仅查询进度、未获授权改文件时。

## 前置检查

1. 读取 `AGENTS.md` 确认规则；查看 `.agents/memory/known-issues.md` 与 `MEMORY.md`。
2. 确认工作区根目录（即 `AGENTS.md` 所在目录），确认有写权限。
3. 检查根目录是否已有 `projects/`、`projects/INDEX.md`：
   - 已存在 → 进入“增量维护”流程，不覆盖已有内容。
   - 不存在 → 进入“全新初始化”流程。
4. 检查是否残留旧结构 `projects/<标识>/STATUS.md`：有则按迁移步骤处理，不直接删除。

## 记忆根解析（本 command 与交接共用）

- 启用 `projects/` 且当前任务能唯一匹配 `INDEX.md` 中的项目 → 记忆根为 `projects/<项目标识>/`。
- 否则 → 记忆根为 `.agents/memory/`。
- 工作区级内容（环境、gen-skill 规则、AI 工作区自身）始终写 `.agents/memory/`，不下沉到项目目录。
- 读取顺序：先读根目录共享内容，再读项目级；冲突时项目级优先，但不得违反工作区级安全规则。

## 执行步骤

### 一、全新初始化

1. 在根目录创建：

   ```text
   projects/
   ├── INDEX.md
   └── <项目标识>/
       ├── current-task.md     # 当前任务交接（覆盖更新）
       ├── MEMORY.md           # 项目长期知识（查重更新）
       └── known-issues.md     # 项目踩坑（查重追加）
   ```

   **不创建 `STATUS.md`**；项目状态直接由 `current-task.md` 表达。

2. 写 `projects/INDEX.md`：路由表（项目标识 | 绝对路径 | 状态 | 最近更新 | 记忆目录）、路径匹配规则、新项目接入流程、记忆根解析、写入与恢复约定。模板见本 command 末尾附录。

3. 对每个已知项目创建三个记忆文件：
   - `current-task.md`：有历史状态时从根 `current-task.md` 或旧 `STATUS.md` 迁移，不凭空编造；
   - `MEMORY.md`：只写项目级长期约定，工作区通用内容留在根目录；
   - `known-issues.md`：只写项目特有的坑与风险。
   - 三个文件的格式与更新规则统一引用 `.agents/commands/session-handoff.md`，本 command 不重复维护模板。

4. 在根 `.agents/memory/MEMORY.md` 顶部加“多项目记忆”节：指向 `projects/INDEX.md`，说明记忆根解析规则与初始化用本 command。

5. 根 `.agents/memory/current-task.md` 只保留工作区级任务状态；项目状态迁出后，保留原历史内容作为记录，不删除。

### 二、增量维护（projects/ 已存在）

1. 读取 `projects/INDEX.md`，核对登记项目与用户给出的绝对路径是否匹配。
2. 新项目：确认路径存在（`Test-Path`）→ 在 INDEX 加一行 → 创建三个记忆文件 → 不动其他项目。
3. 已有项目：只更新对应 `current-task.md` 或缺失文件，不覆盖其他项目，不批量重写。
4. 旧结构迁移：若存在 `projects/<标识>/STATUS.md` 且 `current-task.md` 不存在：
   - 把 STATUS.md 的“已完成 / 当前问题 / 下一步计划 / 技术决策”迁入 `current-task.md`；
   - STATUS.md 保留原位并标注“已迁移，见 current-task.md”；
   - 删除 STATUS.md 必须先获得用户明确授权。

## 输出

- `projects/INDEX.md` 与各项目记忆文件的路径清单。
- 新增 / 修改 / 未改动 / 迁移的文件分类说明。
- 新对话恢复用法：给出项目绝对路径 → AI 查 INDEX → 读项目 `current-task.md`（以及根与项目的 `known-issues.md` / `MEMORY.md`）→ 从“下一步计划”继续。

## 约束与红线

- 只动 `projects/` 与根 `.agents/memory/` 的指针；不碰 `.ai-workspace/` 的分析产物。
- 不创建 `STATUS.md`；已存在的旧文件按迁移步骤处理，不擅自删除。
- 不覆盖已有记忆文件；更新用增量方式，保留历史。
- 绝对路径必须先验证存在，不存在则询问用户，不猜测。
- 不写入密钥 / Token / 个人敏感信息。
- 阶段收尾追加根级 `.agents/memory/worklog.md`（AGENTS.md 规则五，worklog 保持全局）。
- 多个会话同时写同一项目记忆文件会互相覆盖；收尾时确认无并发写。

## 附录：INDEX.md 模板

```md
# 多项目索引

> 最后更新：YYYY-MM-DD HH:mm
> 记忆根规则：能唯一匹配本表项目时，记忆文件位于 `projects/<项目标识>/`；否则使用 `.agents/memory/`。

## 路由表

| 项目标识 | 绝对路径 | 状态 | 最近更新 | 记忆目录 |
|---|---|---|---|---|
| <标识> | <绝对路径> | 进行中 / 等待确认 / 已完成 | YYYY-MM-DD | `projects/<标识>/` |

## 路径匹配规则

1. 用户给出绝对路径时，按最长前缀匹配本表。
2. 匹配唯一 → 直接使用该项目记忆目录。
3. 匹配不到或多个命中 → 先询问用户，不猜测。
4. 同一路径新增项目时先查重，避免重复登记。

## 新项目接入

1. 验证绝对路径存在。
2. 在路由表新增一行。
3. 创建 `projects/<标识>/{current-task.md,MEMORY.md,known-issues.md}`。
4. 不通读、不改写其他项目文件。

## 写入与恢复

- `current-task.md`：交接时覆盖更新。
- `MEMORY.md`：对话中产生长期知识时查重更新（不限于交接）。
- `known-issues.md`：确认原因或解决方式后追加/修订（不限于交接）。
- `worklog.md`：始终写工作区根目录 `.agents/memory/worklog.md`。
```
