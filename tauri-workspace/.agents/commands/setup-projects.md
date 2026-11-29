# Command：setup-projects（初始化/维护多项目状态结构）

在共用工作区需要按项目隔离进度状态时手动触发，建立根目录 `projects/` 结构并接好 AI 读取路径。
平时不需要执行；只在"开始用多项目管理"或"新增/维护项目状态"时运行。

## 触发条件

- 用户明确要求初始化多项目结构（如 `/setup-projects`、"建 projects 结构"）。
- 新对话给出未登记的绝对路径，需要初始化该项目状态。
- 需要补全/修复 `projects/` 与 `MEMORY.md` / `current-task.md` 的指针。

不触发：单项目对话、仅查询进度、未获授权改文件时。

## 前置检查

1. 读取 `AGENTS.md` 确认规则；查看 `.agents/memory/known-issues.md`。
2. 确认工作区根目录（即 `AGENTS.md` 所在目录），确认有写权限。
3. 检查根目录是否已有 `projects/`、`projects/INDEX.md`：
   - 已存在 → 进入"增量维护"流程，不覆盖已有内容。
   - 不存在 → 进入"全新初始化"流程。
4. 检查 `.agents/memory/MEMORY.md`、`current-task.md` 是否已含指向 `projects/` 的指针。

## 执行步骤

### 一、全新初始化

1. 在根目录创建：
   ```
   projects/
   ├── INDEX.md
   └── <项目标识>/
       └── STATUS.md
   ```
2. 写 `projects/INDEX.md`：路由表（项目标识 | 绝对路径 | `STATUS.md` 相对路径 | 状态）、路径匹配规则、新项目接入流程、STATUS 模板、写入与恢复约定。
   - 模板可直接复制本 command 末尾的附录。
3. 对每个已知项目写 `projects/<标识>/STATUS.md`，内容与结构见附录模板；有历史状态时从 `current-task.md` 迁移，不凭空编造。
4. 在 `MEMORY.md` 顶部加"多项目状态"节：指向 `projects/INDEX.md`，说明初始化用本 command，说明分析产物仍放 `.ai-workspace/`。追加到用户偏好：新对话按绝对路径查 INDEX。
5. 在 `current-task.md` 顶部加说明：多项目状态已迁至 `projects/`，本文件保留历史备份；不删除原历史内容。

### 二、增量维护（projects/ 已存在）

1. 读取 `projects/INDEX.md`，核对登记项目与用户给出的绝对路径是否匹配。
2. 新项目：确认路径存在（`ls` / `Test-Path`）→ 在 INDEX 加一行 → 建 `projects/<标识>/STATUS.md` 并初始化 → 不动其他项目。
3. 已有项目：只更新对应 `STATUS.md`，不覆盖其他项目。
4. 指针缺失时补写 `MEMORY.md` / `current-task.md` 的指向语句，不改动其他内容。

## 输出

- `projects/INDEX.md` 与对应 `STATUS.md` 的路径清单。
- 新增 / 修改 / 未改动的文件分类说明。
- 新对话恢复用法：给出项目绝对路径 → AI 查 INDEX → 读 STATUS → 从"下一步计划"继续。

## 约束与红线

- 只动 `projects/`、`MEMORY.md`、`current-task.md`；不碰 `.ai-workspace/` 的分析产物。
- 不覆盖已有 `STATUS.md`；更新用增量方式，保留历史。
- 绝对路径必须先验证存在，不存在则询问用户，不猜测。
- 不写入密钥 / Token / 个人敏感信息。
- 阶段收尾追加 `.agents/memory/worklog.md`（AGENTS.md 规则五）。
- 多个会话同时写同一 `STATUS.md` 会互相覆盖；收尾时确认无并发写。

## 附录：STATUS.md 模板

```md
# <项目标识> 当前状态

> 最后更新：YYYY-MM-DD HH:mm
> 项目根目录：<绝对路径>
> 状态：进行中 / 等待确认 / 已完成
> 当前目标：一句话

## 已完成
- …

## 修改过的文件
- 新增 / 修改 / 删除 / 重命名

## 当前问题
- 暂无阻塞问题 / 具体问题

## 下一步计划
1. …

## 重要技术决策
- …

## 恢复说明
新 Session 读本文件 + MEMORY.md + known-issues.md，核对实际路径与 git status 后从「下一步计划」继续。
```
