AI Workspace Version: 1.1.7

# Rust AI 开发工作区

## Project Overview

本工作区是 Rust 技术知识库与 AI 开发辅助体系，服务于 Rust 项目的学习、开发、调试、维护、重构、性能优化与跨平台开发。它不是某个业务 Crate 的源码仓库，而是供 AI Agent 在 Rust 项目中工作时参考的知识与流程入口。

- 知识库总览：[README.md](README.md)
- 项目说明：[PROJECT.md](PROJECT.md)
- 知识库版本与维护：[VERSION.md](VERSION.md)
- 官方文档与权威资料索引：[.agents/docs/references-official.md](.agents/docs/references-official.md)

## Technology Stack

- Rust 1.100.0 stable（x86_64-pc-windows-msvc），cargo 1.100.0（本机实测）
- 默认 Edition：Rust 2024；兼容说明见 [.agents/docs/toolchain.md](.agents/docs/toolchain.md)
- 已安装目标：`x86_64-pc-windows-msvc`、`wasm32-unknown-unknown`
- 本机脚本入口：PowerShell 7.6.9（`pwsh`）；Shell 为 Git Bash
- 详细环境事实见 [.agents/docs/environment.md](.agents/docs/environment.md)

## Architecture

```text
工作区根目录
├── AGENTS.md                 # AI 总入口与强制规则（本文件）
├── README.md                 # 知识库目录与快速定位
├── PROJECT.md                # 工作区定位与环境基线
├── VERSION.md                # 知识库版本记录
├── .agents/
│   ├── docs/                  # 技术知识库、环境与安全规则
│   ├── skills/                # 面向开发场景的 AI Skills
│   ├── commands/              # 可复用任务入口
│   └── memory/                # 工作日志与已知坑
└── .ai-workspace/             # AI 中间产物（被 .gitignore 忽略）
```

AI 资源分层：`.agents/docs/` 保存“是什么/为什么”，`.agents/skills/` 保存“这类任务怎么理解和组织”，`.agents/commands/` 保存“具体任务怎么描述”，`AGENTS.md` 保存“进入项目必须遵守的规则”。

## Development Philosophy

- 以 Rust 官方资料（`doc.rust-lang.org`、`docs.rs`、项目官方仓库）为权威来源；不确定的 API 标注“待核实”，不编造。
- 优先使用 Rust Stable 与成熟 Crate；Nightly 特性单独标记。
- 优先使用标准库解决问题，避免不必要依赖；新增依赖前检查现有依赖是否已具备能力。
- 合理使用所有权、借用和生命周期，避免滥用 `Clone`；不要用 `unsafe` 绕过借用检查器。
- 异步项目先明确 Runtime，避免混用不兼容运行时；生产代码避免滥用 `unwrap`/`expect`。
- 修改前先检查 `Cargo.toml`、`Cargo.lock`、`rust-toolchain.toml` 与目录结构；不随意升级依赖或切换 Edition。

## AI Resources

按任务类型阅读：

| 场景 | 优先阅读 |
|---|---|
| 语言/所有权/生命周期/错误 | `.agents/docs/language-basics.md`、`ownership-and-memory.md`、`error-handling.md`、`advanced-types.md` |
| 工具链/Cargo/Workspace | `.agents/docs/toolchain.md`、`cargo-workspace.md`、`command-cheatsheet.md` |
| 标准库/常用 Crate | `.agents/docs/standard-library.md`、`crates-index.md`、`crate-cheatsheet.md` |
| 异步/并发 | `.agents/docs/async-fundamentals.md`、`tokio.md`、`concurrency.md` |
| Web/数据库/配置/CLI | `.agents/docs/web-frameworks.md`、`crates-database.md`、`crates-config.md`、`crates-cli.md` |
| 系统/Windows/FFI/WASM/跨平台 | `.agents/docs/systems-programming.md`、`windows-development.md`、`ffi.md`、`wasm.md`、`cross-platform.md` |
| 测试/质量/性能 | `.agents/docs/testing.md`、`code-quality.md`、`performance-profiling.md`、`performance-optimization.md` |
| 架构/规范/工程实践 | `.agents/docs/architecture.md`、`engineering-practices.md`、`ai-development-guidelines.md` |
| 具体开发场景 | `.agents/skills/INDEX.md` 中对应的 Skill |

## Development Workflow

1. 开始任务：读取本文件与 [.agents/docs/environment.md](.agents/docs/environment.md)，查看 [.agents/memory/known-issues.md](.agents/memory/known-issues.md)。
2. 分析现状：检查项目 `Cargo.toml`、`Cargo.lock`、`src/`、测试和已有文档；确认 Edition、Runtime、依赖与架构。
3. 选择资料：按上表读取对应 Skill 与 Docs；复杂主题沿文档相对链接继续深入。
4. 实施修改：小步修改，优先 `cargo check` 快速反馈，按项目流程执行 `cargo fmt`、`cargo clippy`、`cargo test`。
5. 验证与交付：如实说明已执行/未执行的检查；将工作摘要追加到 [.agents/memory/worklog.md](.agents/memory/worklog.md)。

## 强制规则

### 规则一：读取确认

AI Agent 开始处理项目任务时，需要先读取 `AGENTS.md`。读取完成后，在首次回复中输出：“我已经读取了AGENTS.md(工作区版本:X.Y.Z),并且会遵守规则”。

其中 `X.Y.Z` 取自 `AGENTS.md` 首行版本行；版本行缺失或格式错误时，输出原文“我已经读取了AGENTS.md,并且会遵守规则”（不带版本段），不得编造版本号。

### 规则二：持续记录坑与长期知识（known-issues.md / MEMORY.md）

开发过程中遇到坑（环境问题、依赖冲突、隐蔽的配置要求、容易复发的 Bug、反直觉的工具或 API 行为等）并确认原因或解决方式后，及时把“现象、原因、解决方式”记录到记忆根目录的 `known-issues.md`；产生具有长期价值的结论、技术选型、架构约定、用户偏好或已验证经验时，及时记录到记忆根目录的 `MEMORY.md`。文件不存在时创建。开始新任务前先查看这两个文件，避免重复踩坑与重复决策。

- **持续记录，不等交接**：只要当前对话产生了值得长期保留的信息，就立即判断归属并写入；不得只依赖 `session-handoff` 或任务结束时的统一整理。
- **记忆根解析**：执行过 `setup-projects` 且当前任务能唯一匹配 `projects/INDEX.md` 中的项目时，记忆根为 `projects/<项目标识>/`；否则为 `.agents/memory/`。
  - 项目级文件：`projects/<项目标识>/known-issues.md`、`MEMORY.md`、`current-task.md`。
  - 工作区级内容（环境、gen-skill 规则、AI 工作区自身）的坑与约定始终写 `.agents/memory/`，不下沉到项目目录。
- **读取顺序**：先读 `.agents/memory/` 的共享内容，再读项目级文件；项目级与工作区级冲突时以项目级为准，但不得违反工作区级安全规则（Git、环境、产物管理）。
- **分工**：`known-issues.md` 记“别再踩这个坑”（现象、原因、解决方式、规避方法、未解决风险）；`MEMORY.md` 记“以后都该这么做”（长期知识、项目背景、重要决策、技术约定、用户偏好、经验总结）。两者不混用。
- **写入门槛**：只写有长期复用价值的内容；聊天内容、当前任务临时状态、一次性调试信息、可直接从源码获得的信息、大量代码、密码与密钥不写入。
- **查重与更新**：先检查已有条目，有则更新或修订，不重复添加；结论被推翻时修改旧条目并说明取代关系。
- **位置模糊时**：无法判断属于项目还是工作区时，先按工作区级写入并注明原因，或询问用户，不要猜测。

### 规则三：环境约束（.agents/docs/environment.md）

开始执行任务前，必须先阅读 .agents/docs/environment.md，并严格按照其中描述的本机环境执行。

不得忽略环境约束，不得自行假设不存在的工具或配置。

- 优先使用 environment.md 中已有的软件和工具。
- 不重复安装已经存在的依赖。
- 不随意修改系统级环境。
- 不改变用户指定的版本。
- 不使用环境中不存在的命令。
- 如果环境信息不足，需要明确说明，而不是自行猜测。
- 生成“安装/运行/构建/环境”相关内容时，以 `.agents/docs/environment.md` 记录的真实版本与路径为准，不虚构版本号或假设默认安装位置。

### 规则四：Git 与危险操作安全（.agents/docs/git_guide.md）

开始执行任何 Git 或文件操作前，必须先阅读 .agents/docs/git_guide.md 并严格遵守。

严格禁止主动执行 `git reset --hard`、`git push --force`、`git clean -fd` 等可能丢失数据或改写历史的操作；任何不确定是否会造成数据丢失的操作，都按照危险操作处理，先向用户说明并获得明确授权后才能执行。

- 默认认为工作区中的所有修改都属于用户，除非能确认是当前任务产生的修改。
- 开始任务前先检查 `git status`、`git diff`、`git diff --cached`。
- 不得为了“恢复干净状态”回退、清理或覆盖用户修改。
- 需要撤销修改时优先使用可逆操作：`git stash push`、备份分支、临时补丁。
- 删除类命令（`rm -rf`、`Remove-Item -Recurse` 等）与修改系统配置的操作按危险操作处理。

### 规则五：工作日志（.agents/memory/worklog.md）

每次 AI 完成一轮实际工作任务、准备向用户交付结果时，必须将本次任务的工作摘要追加记录到当前项目 `.agents/memory/worklog.md`。不得仅在用户明确要求时才记录。

- 记录位置固定为当前项目的 `.agents/memory/worklog.md`（不是 gen-skill 自身的 `docs/changelog.md`，也不是项目的版本 CHANGELOG）；`.agents/memory/` 目录不存在时创建。
- 每条记录包含：日期与任务标题、任务目标、完成内容、文件变更清单、重要方法与符号变更、验证结果、遗留问题。
- 文件变更清单区分四类：新增（路径 + 用途）、修改（路径 + 主要修改内容与原因）、删除（路径 + 删除原因）、重命名或移动（原路径 → 新路径 + 原因）；某类不存在时明确写“无”。
- 重要代码变更记录到符号级别（类名、方法名、字段名、接口名）及变化原因与影响；格式调整等小改动只记路径和简要说明。
- 验证结果只记录实际执行过的构建、测试、静态检查及真实结果；未执行时标注“未验证”及原因。
- 只追加，不删除或覆盖已有记录；写入前先查看现有内容，避免对同一任务重复记录。
- 只记录本次对话实际完成的工作：未执行的操作、未验证的结果、推测性结论不得写成已完成事实。
- 纯分析、排查、设计或配置讨论类任务也记录有实际价值的结论与决策；纯寒暄不写入。
- 同一任务跨多轮交流时形成连续记录，不每轮重复写入相同内容。
- 日志记录不与 Git 提交绑定；工作目录不是 Git 仓库或没有代码修改时仍按规则记录。
- 因权限、环境等原因无法写入时，明确告知用户失败原因，不得假装记录成功。
- 向用户汇报任务结果时，简要说明已更新 `.agents/memory/worklog.md`。
- `.agents/memory/worklog.md` 超过 1000 行时，按时间分卷归档到 `.agents/memory/worklog/`，在worklog.md 中维护归档索引，迁移时完整保留原始记录并核对无遗漏、截断或重复。

### 规则六：中间产物管理（.agents/docs/artifact_guide.md）

开发过程中产生的中间产物（解压源码、辅助脚本、临时文件、分析报告、缓存等）必须按 .agents/docs/artifact_guide.md 的规范集中管理，禁止散落在项目根目录、源码目录等无关位置；一次性临时文件在任务结束后必须清理，可复用资源不得随意删除,禁止执行cargo clean。

- 中间产物统一放入项目根目录 `.ai-workspace/`（extracted / scripts / temp / reports / cache），按类型归位。
- 一次性临时脚本用完必须清理；可复用脚本、第三方参考源码长期保留，不得误删。
- `.ai-workspace/` 必须被 `.gitignore` 忽略，并用 `git check-ignore` 验证。
- 首次应用时按 artifact_guide.md 第四节做一次全面整理；日常开发按第五节持续遵守。
- 对无法确认用途的文件保留原位并记录原因，不做危险清理。

### 规则七：会话交接（.agents/commands/session-handoff.md）

- 长会话、一个完整任务阶段结束或准备切换独立任务时，阅读并按 `.agents/commands/session-handoff.md` 生成任务交接记录。
- 用户要求“检查是否需要交接”时，只按该 command 的检查模式评估并给出结论，不写入任何文件。
- 交接只负责 `current-task.md`（当前进展、未完成任务、关键上下文、下一步计划）；`known-issues.md` 与 `MEMORY.md` 的更新由规则二在对话过程中持续完成，交接时只做遗漏检查。
- 记忆根解析与规则二一致：启用了 `projects/` 多项目结构且能唯一匹配项目时，`current-task.md` 写入 `projects/<项目标识>/`，否则写 `.agents/memory/`。
- 交接记录只描述当前可继续执行的状态，不复制完整对话历史或原始日志。
