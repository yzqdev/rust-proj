AI Workspace Version: 1.1.7

# Tauri AI Workspace v1.0.0

> 知识库版本：v1.0.0（初始版本，2026-11-27）
> 工作区结构版本：1.1.7（对齐 gen-skill，用于工作区规则升级；与知识库内容版本分开维护）

## Project Overview

本工作区是 **Tauri 2 桌面应用开发的 AI 知识库与工作流程入口**，不是某个业务应用的源码仓库。它服务于：

- 创建和初始化 Tauri 2 项目
- 规划 Rust 后端与 Vue/React 前端结构
- 设计前后端 IPC、权限与窗口交互
- 集成 SQLite、本地存储、系统能力
- 调试、测试、性能优化
- 打包、签名、发布与自动更新

工作区中的文档用于让 AI 在进入 Tauri 项目时快速建立上下文：项目是什么、技术栈是什么、代码如何组织、某类任务应该参考哪个 Skill、哪些写法是 Tauri 2 而不是 Tauri 1。

- 知识索引与任务入口：[.agents/skills/INDEX.md](.agents/skills/INDEX.md)
- 官方资料与版本基线：[.agents/docs/references-official.md](.agents/docs/references-official.md)
- 命令速查：[.agents/docs/command-cheatsheet.md](.agents/docs/command-cheatsheet.md)
- 配置字段：[.agents/docs/config-reference.md](.agents/docs/config-reference.md)
- 插件清单：[.agents/docs/plugins-catalog.md](.agents/docs/plugins-catalog.md)
- 与 Rust 工作区的分工：[.agents/docs/rust-reuse.md](.agents/docs/rust-reuse.md)

## Technology Stack

| 技术 | 基线 | 说明 |
|---|---|---|
| Tauri | 2.12.x（crate 2.12.7 / CLI 2.12.6，2026-11-27 查询） | 只写 Tauri 2 API，不混用 v1 的 allowlist 写法 |
| Rust | 1.100.0 stable（x86_64-pc-windows-msvc） | 本机实测 |
| Node.js / pnpm | 26.13.0 / 12.18.0 | 本机实测 |
| TypeScript | 以项目 `package.json` 为准 | 建议 strict |
| Vue 3 | 以项目安装为准 | Composition API + `<script setup>` |
| React | 以项目安装为准 | 函数组件 + Hooks |
| Vite | 8.x（本机查询 8.3.8） | Tauri 官方模板默认 |
| Tailwind CSS | 4.x（本机查询 4.3.5） | CSS-first 配置，不沿用 v3 的 `tailwind.config.js` 习惯 |
| Element Plus | Vue 3 版本 | 管理类桌面应用常用 |
| WebView2 | 158.0.4370.45（本机） | Windows 运行时依赖 |
| Visual Studio | 2026 Professional，含 MSVC | Windows 编译环境 |

版本细节与官方链接见 [.agents/docs/references-official.md](.agents/docs/references-official.md)。不要虚构版本号；不确定时标注"待核实"。

## Architecture

```text
tauri-workspace/
├── AGENTS.md                     # AI 总入口与强制规则（本文件）
├── goal.md                       # 本工作区的生成目标（需求来源）
├── .agents/
│   ├── docs/                     # 技术事实、配置、插件、命令、排查索引
│   ├── skills/                   # 15 个场景化开发指南
│   │   └── INDEX.md
│   ├── commands/                 # 可复用任务入口
│   └── memory/                   # 工作日志与已知坑
├── .ai-workspace/                # AI 中间产物（被 .gitignore 忽略）
└── .gitignore
```

分层职责：

```text
AGENTS.md        进入工作区必须遵守什么
docs/            技术与项目事实（是什么、字段是什么、官方资料在哪）
skills/          某类开发场景怎么理解和组织
commands/        具体任务怎么描述与执行
memory/          做过什么、踩过什么坑
```

## Directory Structure

### docs

| 文件 | 内容 |
|---|---|
| `environment.md` | 本机环境事实与硬性约束（必读） |
| `git_guide.md` | Git 与危险操作安全规则（必读） |
| `artifact_guide.md` | 中间产物管理规范（必读） |
| `references-official.md` | 版本基线、官方文档与仓库链接 |
| `command-cheatsheet.md` | Tauri CLI / Cargo / pnpm 命令、执行目录、PowerShell 示例 |
| `config-reference.md` | `tauri.conf.json` 字段、capabilities 结构、常见错误 |
| `plugins-catalog.md` | 官方插件清单、默认权限、选型建议 |
| `crates-catalog.md` | Tauri 后端常用 Rust crate |
| `frontend-libraries.md` | 前端库适用性 |
| `dev-tools.md` | Rust/前端/调试/打包工具与本机状态 |
| `mcp-and-ai-tools.md` | MCP 服务、AI 辅助工作流与安全边界 |
| `troubleshooting.md` | 按现象归类的问题排查索引 |
| `rust-reuse.md` | 与 `F:\rust-proj\rust-workspace` 的知识分工与可复用资料 |

### skills

15 个 Skill：`tauri-core`、`tauri-project`、`tauri-command`、`tauri-ipc`、`tauri-plugin`、`tauri-security`、`tauri-window`、`tauri-frontend`、`tauri-database`、`tauri-windows`、`tauri-cross-platform`、`tauri-architecture`、`tauri-debug`、`tauri-performance`、`tauri-release`。索引见 [.agents/skills/INDEX.md](.agents/skills/INDEX.md)。

### commands

| 文件 | 任务 |
|---|---|
| `create-tauri-app.md` | 新建或接入 Tauri 项目 |
| `add-tauri-plugin.md` | 添加/配置插件与权限 |
| `debug-tauri-issue.md` | 排查白屏、IPC、权限、打包问题 |
| `review-tauri-security.md` | 审查权限、CSP、远程内容与输入处理 |
| `release-tauri-app.md` | 打包、签名、发布与自动更新 |
| `upgrade-ai-workspace.md` | 升级本 AI 工作区（gen-skill 提供） |
| `setup-projects.md` | 多项目状态结构初始化（gen-skill 提供，通常不执行） |
| `session-handoff.md` | 会话交接与长期记忆（gen-skill 提供；长会话/阶段结束时触发，known-issues/MEMORY 由规则二持续维护） |

## Development Philosophy

- **Tauri 2 为准**：看到 `allowlist`、`@tauri-apps/api/tauri`、`shell.open`、`window.__TAURI__.tauri` 时，先判断是否为 Tauri 1 资料，不直接套用。
- **Rust 负责能力，前端负责界面**：文件、数据库、系统 API、长任务放 Rust；展示、路由、表单放前端。
- **权限最小化**：ACL 默认收紧；文件、HTTP、Shell 必须限定 scope，不为了调试方便长期放开。
- **前后端边界清晰**：命令不写 SQL，service 不依赖窗口细节，DTO 与实体分离。
- **不确定就标注**：无法从官方文档或实际代码确认的 API、字段、版本，写"待核实"并说明验证方式。
- **先测量再优化**：性能改动要有基线数据，不用"感觉更快"作为结论。
- **示例要完整**：前端 `invoke` 必须配 Rust 命令注册与权限；不展示无法运行的伪代码。

## AI Resources

按任务类型阅读：

| 场景 | 优先阅读 |
|---|---|
| 刚开始接触 Tauri | [tauri-core](.agents/skills/tauri-core/SKILL.md) → [tauri-project](.agents/skills/tauri-project/SKILL.md) |
| 写后端命令/状态/异步 | [tauri-command](.agents/skills/tauri-command/SKILL.md) |
| 设计前后端接口/事件/进度 | [tauri-ipc](.agents/skills/tauri-ipc/SKILL.md) |
| 用插件/开发插件 | [tauri-plugin](.agents/skills/tauri-plugin/SKILL.md) + [plugins-catalog](.agents/docs/plugins-catalog.md) |
| 权限被拒/收紧权限/CSP | [tauri-security](.agents/skills/tauri-security/SKILL.md) |
| 多窗口/托盘/菜单/快捷键 | [tauri-window](.agents/skills/tauri-window/SKILL.md) |
| Vue/React/Vite/Tailwind | [tauri-frontend](.agents/skills/tauri-frontend/SKILL.md) |
| SQLite/迁移/配置存储 | [tauri-database](.agents/skills/tauri-database/SKILL.md) |
| Windows API/注册表/UAC | [tauri-windows](.agents/skills/tauri-windows/SKILL.md) |
| macOS/Linux 适配 | [tauri-cross-platform](.agents/skills/tauri-cross-platform/SKILL.md) |
| 项目越写越乱 | [tauri-architecture](.agents/skills/tauri-architecture/SKILL.md) |
| 白屏/命令失败/写测试 | [tauri-debug](.agents/skills/tauri-debug/SKILL.md) + [troubleshooting](.agents/docs/troubleshooting.md) |
| 启动慢/卡顿/包体大 | [tauri-performance](.agents/skills/tauri-performance/SKILL.md) |
| 打包/签名/自动更新 | [tauri-release](.agents/skills/tauri-release/SKILL.md) |
| 工具安装/版本/常用命令 | [dev-tools](.agents/docs/dev-tools.md) + [command-cheatsheet](.agents/docs/command-cheatsheet.md) |
| MCP/浏览器调试/文档检索 | [mcp-and-ai-tools](.agents/docs/mcp-and-ai-tools.md) |
| 通用 Rust 语言问题 | `F:\rust-proj\rust-workspace\.agents\docs\` 与 `skills\` |

## Skill 调用规则

1. 先读相关 `SKILL.md` 建立整体认知，需要细节时再进入对应 `references/`。
2. Skill 中的"必须/禁止"只用于真正影响正确性的约束；不要把普通建议升级为硬性规则。
3. 同一事实以 docs 为权威来源：版本、命令、配置字段、插件清单不在 Skill 中重复维护。
4. 跨工作区问题先读 `.agents/docs/rust-reuse.md`，再决定查本工作区还是 Rust 工作区。
5. 使用 Skill 中的代码示例时，补齐该示例依赖的配置、权限与注册代码，不直接粘贴半截示例。

## 与 Rust 工作区的知识复用

- Rust 通用知识（所有权、Trait、Cargo、异步基础、测试基础、性能基础、Windows 开发通用用法）以 `F:\rust-proj\rust-workspace` 为准。
- 本工作区只保留 Tauri 语境下的差异与集成方式，不复制整份 Rust 文档。
- 引用方式与可复用文件清单见 [.agents/docs/rust-reuse.md](.agents/docs/rust-reuse.md)。
- 不修改 Rust 工作区，除非用户明确要求并确认影响范围。

## Mandatory Rules

### 规则一：读取确认

AI Agent 开始处理任务时，需要先读取 `AGENTS.md`。读取完成后，在首次回复中输出：

> 我已经读取了AGENTS.md(工作区版本:X.Y.Z),并且会遵守规则

其中 `X.Y.Z` 取自本文件首行版本行（当前为 `1.1.7`）。版本行缺失或格式错误时，输出原文："我已经读取了AGENTS.md,并且会遵守规则"（不带版本段），不得编造版本号。

### 规则二：持续记录坑与长期知识（known-issues.md / MEMORY.md）

开发过程中遇到坑（环境问题、依赖冲突、隐蔽的配置要求、容易复发的 Bug、反直觉的工具或 API 行为等）并确认原因或解决方式后，及时把"现象、原因、解决方式"记录到记忆根目录的 `known-issues.md`；产生具有长期价值的结论、技术选型、架构约定、用户偏好或已验证经验时，及时记录到记忆根目录的 `MEMORY.md`。文件不存在时创建。开始新任务前先查看这两个文件，避免重复踩坑与重复决策。

- **持续记录，不等交接**：只要当前对话产生了值得长期保留的信息，就立即判断归属并写入；不得只依赖 `session-handoff` 或任务结束时的统一整理。
- **记忆根解析**：执行过 `setup-projects` 且当前任务能唯一匹配 `projects/INDEX.md` 中的项目时，记忆根为 `projects/<项目标识>/`；否则为 `.agents/memory/`。
  - 项目级文件：`projects/<项目标识>/known-issues.md`、`MEMORY.md`、`current-task.md`。
  - 工作区级内容（环境、gen-skill 规则、AI 工作区自身）的坑与约定始终写 `.agents/memory/`，不下沉到项目目录。
- **读取顺序**：先读 `.agents/memory/` 的共享内容，再读项目级文件；项目级与工作区级冲突时以项目级为准，但不得违反工作区级安全规则（Git、环境、产物管理）。
- **分工**：`known-issues.md` 记"别再踩这个坑"（现象、原因、解决方式、规避方法、未解决风险）；`MEMORY.md` 记"以后都该这么做"（长期知识、项目背景、重要决策、技术约定、用户偏好、经验总结）。两者不混用。
- **写入门槛**：只写有长期复用价值的内容；聊天内容、当前任务临时状态、一次性调试信息、可直接从源码获得的信息、大量代码、密码与密钥不写入。
- **查重与更新**：先检查已有条目，有则更新或修订，不重复添加；结论被推翻时修改旧条目并说明取代关系。
- **位置模糊时**：无法判断属于项目还是工作区时，先按工作区级写入并注明原因，或询问用户，不要猜测。

### 规则三：环境约束

开始执行任务前，必须先阅读 .agents/docs/environment.md，并严格按照其中描述的本机环境执行。

不得忽略环境约束，不得自行假设不存在的工具或配置。

- 优先使用 environment.md 中已有的软件和工具。
- 不重复安装已经存在的依赖。
- 不随意修改系统级环境。
- 不改变用户指定的版本。
- 不使用环境中不存在的命令。
- 如果环境信息不足，需要明确说明，而不是自行猜测。

补充：本机 Tauri CLI 未全局安装，使用项目内 `pnpm tauri`；不要假设 `cargo tauri` 可用。本机未安装 Docker。

### 规则四：Git 与危险操作安全

开始执行任何 Git 或文件操作前，必须先阅读 .agents/docs/git_guide.md 并严格遵守。

严格禁止主动执行 `git reset --hard`、`git push --force`、`git clean -fd` 等可能丢失数据或改写历史的操作；任何不确定是否会造成数据丢失的操作，都按照危险操作处理，先向用户说明并获得明确授权后才能执行。

- 默认认为工作区中的所有修改都属于用户，除非能确认是当前任务产生的修改。
- 开始任务前先检查 `git status`、`git diff`、`git diff --cached`。
- 不得为了"恢复干净状态"回退、清理或覆盖用户修改。
- 需要撤销修改时优先使用可逆操作：`git stash push`、备份分支、临时补丁。
- 删除类命令（`rm -rf`、`Remove-Item -Recurse` 等）与修改系统配置的操作按危险操作处理。

### 规则五：工作日志

每次 AI 完成一轮实际工作任务、准备向用户交付结果时，必须将本次任务的工作摘要追加记录到当前项目 `.agents/memory/worklog.md`。不得仅在用户明确要求时才记录。

- 记录位置固定为当前项目的 `.agents/memory/worklog.md`（不是 gen-skill 自身的 `docs/changelog.md`，也不是项目的版本 CHANGELOG）；`.agents/memory/` 目录不存在时创建。
- 每条记录包含：日期与任务标题、任务目标、完成内容、文件变更清单、重要方法与符号变更、验证结果、遗留问题。
- 格式沿用文件中已有记录的格式；文件不存在时创建，并采用清晰、统一、便于长期维护的 Markdown 格式。
- 只追加，不删除或覆盖已有记录；写入前先查看现有内容，避免对同一任务重复记录。
- 只记录本次对话中实际完成的工作：未执行的操作、未验证的结果、推测性结论不得写成已完成事实；任务部分完成、失败或受阻时，如实记录已完成内容、失败原因与待处理事项。
- 纯分析、排查、设计或配置讨论类任务也应记录有实际价值的结论与决策；纯寒暄、无实质内容的对话不写入。
- 同一任务跨多轮交流时，形成连续、可追踪的记录，不要每轮重复写入相同内容。
- 日志记录不与 Git 提交绑定：工作目录不是 Git 仓库、或本次没有代码修改时，仍按上述规则记录。
- 因权限、环境等原因无法写入时，明确告知用户失败原因，不得假装已记录成功。
- 向用户汇报任务结果时，简要说明已更新 `.agents/memory/worklog.md`。

文件变更清单以实际变更为依据，区分新增、修改、删除、重命名/移动四类，无则写"无"；仅阅读未修改的文件不纳入。验证结果只记录实际执行过的构建、测试、检查；未执行时标注"未验证"及原因。worklog.md 超过 1000 行时按时间分卷归档到 `.agents/memory/worklog/`，并在文件内维护归档索引。

### 规则六：中间产物管理

开发过程中产生的中间产物（解压源码、辅助脚本、临时文件、分析报告、缓存等）必须按 .agents/docs/artifact_guide.md 的规范集中管理，禁止散落在项目根目录、源码目录等无关位置；一次性临时文件在任务结束后必须清理，可复用资源不得随意删除,禁止执行cargo clean。

- 中间产物统一放入项目根目录 `.ai-workspace/`（extracted / scripts / temp / reports / cache），按类型归位。
- 一次性临时脚本用完必须清理；可复用脚本、第三方参考源码长期保留，不得误删。
- `.ai-workspace/` 必须被 `.gitignore` 忽略，并用 `git check-ignore` 验证。
- 首次应用时按 artifact_guide.md 第四节做一次全面整理；日常开发按第五节持续遵守。
- 对无法确认用途的文件保留原位并记录原因，不做危险清理。

### 规则七：会话交接（.agents/commands/session-handoff.md）

长会话、一个完整任务阶段结束或准备切换独立任务时，阅读并按 `.agents/commands/session-handoff.md` 生成任务交接记录。

- 用户要求"检查是否需要交接"时，只按该 command 的检查模式评估并给出结论，不写入任何文件。
- 交接只负责 `current-task.md`（当前进展、未完成任务、关键上下文、下一步计划）；`known-issues.md` 与 `MEMORY.md` 的更新由规则二在对话过程中持续完成，交接时只做遗漏检查。
- 记忆根解析与规则二一致：启用了 `projects/` 多项目结构且能唯一匹配项目时，`current-task.md` 写入 `projects/<项目标识>/`，否则写 `.agents/memory/`。
- 交接记录只描述当前可继续执行的状态，不复制完整对话历史或原始日志。

## Development Workflow

| 任务 | 入口 |
|---|---|
| 新建项目 | `.agents/commands/create-tauri-app.md` |
| 添加插件 | `.agents/commands/add-tauri-plugin.md` |
| 排查问题 | `.agents/commands/debug-tauri-issue.md` |
| 安全审查 | `.agents/commands/review-tauri-security.md` |
| 打包发布 | `.agents/commands/release-tauri-app.md` |
| 会话交接 | `.agents/commands/session-handoff.md` |
| 升级工作区 | `.agents/commands/upgrade-ai-workspace.md` |

## Version & Maintenance

- 知识库版本：v1.0.0（2026-11-27 初始生成）。
- 工作区结构版本：1.1.7，对齐 gen-skill；升级规则时同步修改首行版本号。
- 每次维护知识库：更新 `AGENTS.md` 的版本说明、在 `.agents/memory/worklog.md` 记录变更，必要时更新 `docs/references-official.md` 的版本基线。
- 不覆盖用户已有的 skills/docs/commands/memory；增量修改优先。
