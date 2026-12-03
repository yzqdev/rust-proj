# 工作日志

记录每次 AI 对话完成的工作摘要。只追加，不删除或覆盖已有记录。

本文件是 AI 的对话工作日志，不是项目的版本变更日志（CHANGELOG）。

## 归档规则

* 本文件超过 1000 行时，将较早的完整记录迁移到 `.agents/memory/worklog/` 下的按时间段拆分的历史文件（如 `2026-10.md`）。
* 本文件保留：本说明、归档索引、最新工作记录。
* 归档索引格式：归档文件路径 + 覆盖时间范围 + 主要内容。
* 迁移必须完整保留原始记录，每条记录只迁移一次，迁移后核对无遗漏、截断、重复。

## 归档索引

| 归档文件 | 覆盖时间范围 | 主要内容 |
|---|---|---|

## 记录格式

## YYYY-MM-DD HH:mm — 任务标题

- 任务目标：
- 完成内容：
- 文件变更：
  - 新增：无
  - 修改：无
  - 删除：无
  - 重命名或移动：无
- 重要方法与符号变更：无
- 验证结果：未验证（原因）
- 遗留问题：无

## 2026-11-27 13:42 — 生成 Rust AI 开发工作区

- 任务目标：按 `work.md` 要求，使用 gen-skill 1.1.5 在当前工作区生成完整 Rust AI 开发工作区与技术知识库。
- 完成内容：
  - 读取 gen-skill 规范（`gen_skill.md`、`ai_guide.md`、`git_guide.md`、`artifact_guide.md`、environment、bootstrap）并复核 Rust 工具链（rustc/cargo 1.99.1、pwsh 7.6.9、wasm32 目标）。
  - 用 bootstrap 初始化 `.agents/` 骨架；写入 `AGENTS.md`（版本 1.1.5、六条强制规则原文）。
  - 生成 48 份 `.agents/docs/` 技术文档：语言基础、所有权、错误处理、高级类型、工具链、Cargo/Workspace、标准库、异步/Tokio/并发、Web/系统/Windows/FFI/WASM/跨平台/桌面/图形/多媒体、Crate 生态、测试/质量/性能/Unsafe、宏、架构/工程实践/AI 规范、速查与官方资料索引。
  - 生成 14 个 Rust 专用 Skills 与 INDEX，覆盖初始化、审查、重构、调试、异步、性能、Unsafe、FFI、WASM、Web、Windows、测试、依赖审计、文档。
  - 生成 4 个任务 commands（init/review/debug/dependency）；保留 bootstrap 复制的 upgrade/setup commands。
  - 生成根目录入口：`README.md`、`PROJECT.md`、`VERSION.md`、`work.md` 保留未改。
  - 建立 `.ai-workspace/` 中间产物目录与说明，清理一次性验证 crate。
- 文件变更：
  - 新增：`AGENTS.md`、`README.md`、`PROJECT.md`、`VERSION.md`、`.agents/docs/` 下 48 份文档、`.agents/skills/` 下 14 个 SKILL.md 与 INDEX.md、`.agents/commands/` 下 4 个 command、`.ai-workspace/README.md` 及子目录。
  - 修改：`.agents/docs/environment.md`（由 bootstrap 复制后补充 2026-11-27 实测快照：`wasm32-unknown-unknown` 已安装、pwsh 7.6.9、uv 0.13.10）；`README.md`（修正相对链接）。
  - 删除：`.ai-workspace/temp/` 中一次性 Rust 验证 crate（任务完成后清理）。
  - 重命名或移动：无。
- 重要方法与符号变更：无业务代码；知识库新增 14 个 Skill 定义与 48 个文档主题；`AGENTS.md` 首行版本为 `AI Workspace Version: 1.1.5`，与 gen-skill frontmatter 对齐。
- 验证结果：
  - 标准库综合示例在 Rust 1.99.1 stable 下用 `cargo run` 实际编译运行成功（输出包含集合/IO/线程/路径等示例结果，只有 dead_code 警告）。
  - Markdown 相对链接扫描：396 条相对链接，修复 README 路径后 broken = 0。
  - `AGENTS.md` 强制规则原文检查：读取确认、环境、Git、中间产物 4 条原文均存在；坑记录与工作日志条款存在。
  - 文档行数：`.agents/docs/` 共 5488 行，单文件最高 298 行（`artifact_guide.md`），无超过 1000 行的文档。
  - `git check-ignore -v .ai-workspace/` 确认父仓库 `.gitignore` 第 8 行忽略 `.ai-workspace/`。
  - 32 份由子 agent 生成的专题文档中，第三方 crate 精确版本/feature 与部分 API 稳定性以“待核实”标注；未逐条联网核对 docs.rs。
- 遗留问题：
  - 第三方 crate 的精确版本与 feature 需在具体项目落地时按 docs.rs 复核。
  - Web/系统/FFI/WASM 等平台相关示例未全部实际构建；需要结合具体项目验证。

## 2026-11-27 14:xx — 创建 Native Shell Todo 桌面应用

- 任务目标：使用 https://nsh.dev/zh-CN/ 的 Native Shell 框架，在 `F:\rust-proj\rust-gui\todo-nsh` 创建 Todo 软件。
- 完成内容：
  - 以官方 `examples/tasks` (v0.7.2) 为骨架，实现 TSX 应用：任务列表、新增任务、完成开关、删除确认、页面导航。
  - 将官方内存示例改造为 NSH `Storage` 持久化（`store.ts` 的 `loadTasks` / `persist`），应用启动时异步加载并渲染 Loading 态。
  - 下载并校验官方 v0.7.2 Windows CLI 到 `.ai-workspace/extracted/nsh-v0.7.2`，不改动系统 PATH。
  - 运行 `nsh check`、`nsh test`：类型检查通过，3 个 UI 测试全部通过。
  - 执行 `nsh package --target windows`：生成可运行目录、zip 与 Inno Setup 安装包。
  - 启动打包后的 `Todo NSH.exe`，通过系统辅助功能添加任务，确认 UI 更新且 `%APPDATA%\com.example.todo-nsh\storage.json` 写入成功。
- 文件变更：
  - 新增：`F:\rust-proj\rust-gui\todo-nsh\App.tsx`（应用入口、导航、加载态）
  - 新增：`F:\rust-proj\rust-gui\todo-nsh\App.test.tsx`（3 个端到端 UI 测试）
  - 新增：`F:\rust-proj\rust-gui\todo-nsh\store.ts`（任务状态与 Storage 持久化）
  - 新增：`F:\rust-proj\rust-gui\todo-nsh\nav.ts`（导航栈路由）
  - 新增：`F:\rust-proj\rust-gui\todo-nsh\components\Header.tsx`（页头）
  - 新增：`F:\rust-proj\rust-gui\todo-nsh\pages\TaskList.tsx`（任务列表与新增）
  - 新增：`F:\rust-proj\rust-gui\todo-nsh\pages\TaskDetail.tsx`（任务详情、完成、删除确认）
  - 新增：`F:\rust-proj\rust-gui\todo-nsh\nsh.json`、`tsconfig.json`、`README.md`
  - 新增：`F:\rust-proj\rust-workspace\.gitignore`（忽略 `.ai-workspace/`）
  - 下载到中间产物目录：`.ai-workspace/extracted/nsh-v0.7.2/`（官方 CLI + 校验文件 + 解压内容）
  - 打包输出：`.nsh/out/Todo NSH/`、`Todo NSH.zip`、`Todo NSH-setup.exe`（属于项目构建产物）
  - 修改：无
  - 删除：无
  - 重命名或移动：无
- 重要方法与符号变更：
  - `store.ts`：`loadTasks()` 异步读取 `Storage.getItem("todos")`，`persist()` 写入 `Storage.setItem`；`allTasks()`、`taskById()`、`addTask()`、`setTaskDone()`、`removeTask()`、`openCount()` 保持官方示例 API 风格。
  - `App.tsx`：`ready` signal 控制 Loading/主界面切换，避免异步存储加载期间首帧渲染空列表。
- 验证结果：
  - `nsh check F:/rust-proj/rust-gui/todo-nsh`：退出码 0。
  - `nsh test F:/rust-proj/rust-gui/todo-nsh`：3 tests passed, 0 failed，退出码 0。
  - `nsh package F:/rust-proj/rust-gui/todo-nsh/App.tsx --target windows -o .../.nsh/out`：成功生成目录、zip 与 setup.exe。
  - 运行打包应用并用辅助功能添加任务：UI 显示“持久化测试 Open”，磁盘 storage.json 写入对应 JSON。
- 遗留问题：
  - `nsh package` 警告 `com.example.todo-nsh` 是示例 id；正式发布前应换成用户自有域名下的 id。
  - 打包后的应用进程此前在 PID 32240 运行；后台任务随后以 exit code 0 结束，当前 `tasklist` 已无该进程。

## 2026-11-27 15:xx — 为 Todo NSH 添加 Node ESM 命令脚本

- 任务目标：在 `F:\rust-proj\rust-gui\todo-nsh` 内编写 Node.js `.mjs` 脚本，统一封装开发、检查、测试、构建、打包、启动与清理命令。
- 完成内容：
  - 新增 `scripts/nsh-tool.mjs`：零依赖 ESM 脚本，支持 `dev/run`、`check`、`test`、`build`、`package`、`clean`、`start`、`doctor`，并支持 `--nsh`、`--entry`、`--out`、打包元数据选项与透传 nsh 参数。
  - 新增 `package.json`：提供 `npm run dev/check/test/build/package/package:win/package:web/start/clean/doctor` 快捷入口。
  - 更新 `README.md`：补充脚本用法、npm 快捷命令和 CLI 覆盖方式。
  - 默认 CLI 指向工作区中间产物中的官方 `nsh` 0.7.2，可通过 `NSH_CLI` 或 `--nsh` 覆盖。
- 文件变更：
  - 新增：`F:\rust-proj\rust-gui\todo-nsh\scripts\nsh-tool.mjs`
  - 新增：`F:\rust-proj\rust-gui\todo-nsh\package.json`
  - 修改：`F:\rust-proj\rust-gui\todo-nsh\README.md`（新增 Node 命令脚本章节）
  - 删除：无
  - 重命名或移动：无
- 重要方法与符号变更：
  - `parseArgs()`：解析命令、选项与 `--` 后的 nsh 透传参数。
  - `resolveNsh()`：定位 CLI，支持路径、PATH 命令、`NSH_CLI` 与默认本地 CLI。
  - `runNsh()`：以项目根目录为 cwd 调用 nsh，继承 stdout/stderr 并传递退出码。
  - `packageArgs()`：组合 `nsh package` 参数，默认 target 为 windows，输出目录按 target 分目录。
  - `cleanPath()`：限制清理范围在项目目录内，避免误删外部路径。
- 验证结果：
  - `node scripts/nsh-tool.mjs --help`：输出完整帮助，退出码 0。
  - `node scripts/nsh-tool.mjs doctor`：识别 Node v26.13.0、win32 x64、nsh 0.7.2，退出码 0。
  - `node scripts/nsh-tool.mjs check`：退出码 0。
  - `node scripts/nsh-tool.mjs test`：3 tests passed, 0 failed，退出码 0。
  - `node scripts/nsh-tool.mjs build`：生成 `.nsh/build`，退出码 0。
  - `npm run doctor`：npm 快捷入口正常，退出码 0。
- 遗留问题：无

## 2026-11-27 15:xx — 将 Todo NSH 命令脚本改为 PowerShell

- 任务目标：按用户要求删除 Node `.mjs` 任务脚本，改为 PowerShell 7 脚本，并保留 npm 快捷命令入口。
- 完成内容：
  - 新增 `scripts/nsh-tool.ps1`：支持 `help/doctor/dev/run/check/test/build/package/clean/start`，提供 `-Target`、`-Nsh`、`-Entry`、`-Out`、`-Name`、`-Id`、`-AppVersion`、`-BuildNumber`、`-Icon`、`-Run`、`-Extra` 参数。
  - 删除 `scripts/nsh-tool.mjs`。
  - 更新 `package.json`：npm scripts 改为通过 `pwsh ./scripts/nsh-tool.ps1 ...` 调用。
  - 更新 `README.md`：命令示例改为 `pwsh scripts/nsh-tool.ps1 ...`，说明仍保留 npm 快捷入口。
  - 记录 pwsh profile 在重定向输出时产生 PSReadLine/Puppy 提示但不影响退出码的已知坑。
- 文件变更：
  - 新增：`F:\rust-proj\rust-gui\todo-nsh\scripts\nsh-tool.ps1`
  - 修改：`F:\rust-proj\rust-gui\todo-nsh\package.json`（npm scripts 改用 pwsh）
  - 修改：`F:\rust-proj\rust-gui\todo-nsh\README.md`（命令说明改为 pwsh）
  - 修改：`F:\rust-proj\rust-workspace\.agents\memory\known-issues.md`（新增 pwsh 提示记录）
  - 删除：`F:\rust-proj\rust-gui\todo-nsh\scripts\nsh-tool.mjs`（用户要求移除 mjs）
  - 重命名或移动：无
- 重要方法与符号变更：
  - `Invoke-Nsh`：统一调用 nsh CLI 并检查 `$LASTEXITCODE`。
  - `Remove-SafePath`：清理输出目录前校验路径必须位于项目目录内。
  - `Show-Help`：输出中文命令帮助。
  - `package` 分支：默认输出到 `.nsh/out/<target>`，支持打包元数据与 `-Run`。
- 验证结果：
  - `pwsh ./scripts/nsh-tool.ps1 help`：输出帮助，退出码 0。
  - `pwsh ./scripts/nsh-tool.ps1 doctor`：识别 PowerShell 7.6.9 与 nsh 0.7.2，退出码 0。
  - `pwsh ./scripts/nsh-tool.ps1 check`：退出码 0。
  - `pwsh ./scripts/nsh-tool.ps1 test`：3 tests passed, 0 failed，退出码 0。
  - `pwsh ./scripts/nsh-tool.ps1 build -Out .nsh/build`：成功生成 `.nsh/build`，退出码 0。
  - `npm run doctor`、`npm run test`：npm 入口通过 pwsh 脚本正常执行。
- 遗留问题：无

## 2026-11-27 16:xx — 修复 PowerShell 脚本项目根目录定位与 nsh 发现

- 任务目标：修复用户反馈的 `.\nsh-tool.ps1 dev` 把入口错算为 `F:\rust-proj\rust-gui\App.tsx` 的问题，并适配已加入 PATH 的 nsh CLI。
- 完成内容：
  - 将项目根目录定位从固定 `Split-Path -Parent $PSScriptRoot` 改为向上查找同时包含 `nsh.json` 与 `App.tsx` 的目录；脚本放在项目根目录或 `scripts/` 子目录均可。
  - CLI 发现顺序改为：`NSH_CLI` 环境变量 → PATH 中的 `nsh` → 本地下载的 nsh 0.7.2 回退路径。
  - 根目录与 scripts 目录各保留一份相同脚本，均修正。
  - README 更新 CLI 说明与脚本位置说明。
- 文件变更：
  - 修改：`F:\rust-proj\rust-gui\todo-nsh\nsh-tool.ps1`（根目录脚本，用户当前使用）
  - 修改：`F:\rust-proj\rust-gui\todo-nsh\scripts\nsh-tool.ps1`（同步修正）
  - 修改：`F:\rust-proj\rust-gui\todo-nsh\README.md`（CLI 与脚本位置说明）
  - 删除：无
  - 重命名或移动：无
- 重要方法与符号变更：
  - `$projectDir`：由脚本所在目录向上探测，直到找到 `nsh.json` + `App.tsx`。
  - `$Nsh` 发现逻辑：优先 PATH 命令，避免仅使用工作区中间产物路径。
- 验证结果：
  - `pwsh ./nsh-tool.ps1 doctor`（根目录）：正确显示项目目录 `todo-nsh`、入口 `App.tsx` 存在。
  - `pwsh ./scripts/nsh-tool.ps1 doctor`（scripts 目录）：同样正确定位。
  - `pwsh ./nsh-tool.ps1 test`：3 tests passed, 0 failed，退出码 0。
- 遗留问题：无

## 2026-11-27 17:xx — 为 todo-nsh 补充 .gitignore

- 任务目标：用户指出忘记添加 gitignore，需要忽略 Native Shell 生成产物与构建输出。
- 完成内容：
  - 新增 `F:\rust-proj\rust-gui\todo-nsh\.gitignore`，忽略 `.nsh/build/`、`.nsh/out/`、`.nsh/rust/`、`.nsh/test/`、`.nsh/types/`、`.nsh/tsconfig.json`、`target/`、编辑器/系统文件。
  - 验证 `git check-ignore -v` 对 `.nsh/build/`、`.nsh/out/`、`target/` 生效。
  - 发现 `.nsh/` 下已有 63 个文件在提交 `6277cba rust nsh` 中被跟踪；`.gitignore` 不会自动取消已跟踪文件，未执行 `git rm --cached`。
- 文件变更：
  - 新增：`F:\rust-proj\rust-gui\todo-nsh\.gitignore`
  - 修改：无
  - 删除：无
  - 重命名或移动：无
- 重要方法与符号变更：无
- 验证结果：
  - `git check-ignore -v rust-gui/todo-nsh/.nsh/build/new.js`：命中 `.gitignore:2:.nsh/build/`。
  - `git check-ignore -v rust-gui/todo-nsh/.nsh/out/x.exe`：命中 `.gitignore:3:.nsh/out/`。
  - `git check-ignore -v rust-gui/todo-nsh/target/debug/x`：命中 `.gitignore:13:target/`。
  - `git status --short`：仅显示新增 `.gitignore`。
- 遗留问题：
  - `.nsh/` 下 63 个此前已跟踪文件仍会继续被 git 跟踪；如需真正从版本控制移除，需用户确认后执行 `git rm --cached -r rust-gui/todo-nsh/.nsh`（保留工作区文件，仅取消跟踪）。
  - 当前 `.gitignore` 忽略了 `.nsh/types/` 与 `.nsh/tsconfig.json`，WebStorm 克隆后首次需运行 `nsh check` / `nsh run` 重新生成类型；如希望克隆即带类型提示，可移除这两条忽略规则。

## 2026-11-27 18:xx — 从 Git 历史清除 .nsh 并强制推送 origin

- 任务目标：用户明确要求把 `rust-gui/todo-nsh/.nsh` 从远程仓库和历史中彻底删除，并强制推送到 origin。
- 完成内容：
  - 执行前用 `git bundle create F:/rust-proj-backup-20261127/rust-proj-full.bundle --all` 完整备份全部引用（69 MB）。
  - 用 `git stash push -u` 备份未提交修改（worklog.md、.gitignore），改写后已 `git stash pop` 恢复。
  - 使用 `/f/deps/uvbin/git-filter-repo.exe`（git filter-repo a40bce5）执行 `git filter-repo --path rust-gui/todo-nsh/.nsh --invert-paths --force`，从全部历史删除该目录。
  - filter-repo 自动移除 origin remote；执行后重新添加 `origin = git@github.com:yzqdev/rust-proj.git`。
  - 执行 `git push --force origin main`，远程 main 从 `6277cba` 更新为 `a290945`。
  - 验证 `git ls-remote origin refs/heads/main` 与本地 HEAD 一致；遍历所有可达提交，`git ls-tree -r` 中已无任何 `rust-gui/todo-nsh/.nsh/` 路径。
- 文件变更：
  - 修改：Git 历史（52 个提交被改写，commit hash 全部变化）；`rust-workspace/.agents/memory/worklog.md`
  - 新增：`F:/rust-proj-backup-20261127/rust-proj-full.bundle`（仓库完整备份，仓库外）
  - 删除：Git 历史中的 `rust-gui/todo-nsh/.nsh/` 全部文件（工作区磁盘上的 `.nsh/` 保留）
  - 重命名或移动：无
- 重要方法与符号变更：无业务代码；`origin/main` 历史根节点变化，其他协作者必须重新 clone 或硬同步。
- 验证结果：
  - `git filter-repo`：Parsed 52 commits，Rewrote the stash，Completely finished。
  - `git push --force origin main`：exit code 0，`+ 6277cba...a290945 main -> main (forced update)`。
  - `git ls-remote origin refs/heads/main`：`a2909454850e9b2831f772d2deadc39082f6dbae`，与 `git rev-parse HEAD` 一致。
  - 全历史路径扫描：未发现任何 `rust-gui/todo-nsh/.nsh/`。
  - `git status --short`：仅 ` M rust-workspace/.agents/memory/worklog.md` 与 `?? rust-gui/todo-nsh/.gitignore`（未提交修改已恢复）。
- 遗留问题：
  - 只推送了 origin；bitbucket/codeup/coding/gitcode/gitcoden/gitee/gitlab 等其他 8 个远程仍是旧历史，未推送（用户仅授权 origin）。
  - GitHub 上旧 commit 的缓存、fork、CI 产物、reflog 快照等第三方副本无法保证清除；需要联系平台或等待 GC。
  - 其他协作者必须重新 clone 或将其本地 main 强制同步到 `a290945`，否则会产生分叉。
  - `.nsh/` 本地构建产物仍在磁盘上，只是不再被 git 跟踪。

## 2026-11-27 创建 tauri-demo 最小 Tauri 2 示例项目

- 任务目标：在 `F:/rust-proj/tauri-app/tauri-demo` 新建最小可运行的 Tauri 示例项目；解决 target 目录膨胀问题。
- 完成内容：
  - 建立 Tauri 2 + Vue 3 + Vite 6 + TypeScript 示例，前端输入名字调用 Rust `greet` 命令并显示结果。
  - 通过 `.cargo/config.toml` 将 Cargo target 外置到 `F:/deps/cargo-target/tauri-demo`，项目内不生成 `target/`。
  - 生成 Tauri 图标集并配置 `tauri.conf.json` 的 `bundle.icon`，修复 Windows 下 `tauri-build` 缺少 `icon.ico` 的构建失败。
  - 安装 npm 依赖并完成前端、Rust 后端构建验证。
- 文件变更：
  - 新增：`tauri-app/tauri-demo/`（完整示例项目：前端、Rust 后端、配置、图标、README、`package-lock.json`、`Cargo.lock`）
  - 修改：无（未改动已有用户文件）
  - 删除：无
  - 重命名或移动：无
- 重要方法与符号变更：
  - `src-tauri/src/main.rs`：`greet(name: &str) -> String`，注册到 `tauri::generate_handler![greet]`；`main()` 使用 `tauri::Builder::default().run(tauri::generate_context!())`。
  - `src/App.vue`：通过 `invoke<string>("greet", { name })` 调用 Rust 命令。
  - `.cargo/config.toml`：`[build] target-dir = "F:/deps/cargo-target/tauri-demo"`。
- 验证结果：
  - `npm install`：added 53 packages；esbuild postinstall 被 npm 11.20.0 的 allowScripts 策略跳过，不影响 Vite 构建。
  - `npm run build`：通过；`vue-tsc --noEmit` 与 `vite build` 均成功。
  - `cargo build --manifest-path src-tauri/Cargo.toml`：通过；生成 `F:/deps/cargo-target/tauri-demo/debug/tauri-demo-app.exe`（约 13 MB）。
  - `ls F:/rust-proj/tauri-app/tauri-demo/target`：不存在，确认 target 外置生效。
- 遗留问题：
  - 未运行 `npm run tauri dev` 启动窗口做 GUI 交互验收；已验证前后端分别可编译。
  - 外部 target 目录当前约 1.85 GB，位于 `F:/deps/cargo-target/tauri-demo`，不计入项目体积。

## 2026-11-27 tauri-demo 包管理器从 npm 改为 pnpm

- 任务目标：用户指出应使用 pnpm（本机 pnpm 12.18.0 已安装，同目录参考项目 `bilibili-video-downloader-main` 也用 pnpm）。修正上一轮误用 npm 的选择。
- 完成内容：
  - 删除 npm 生成的 `package-lock.json` 与 `node_modules`，改用 `pnpm install` 生成 `pnpm-lock.yaml`。
  - `package.json` 增加 `packageManager: "pnpm@12.18.0"`。
  - `tauri.conf.json` 的 `beforeDevCommand`/`beforeBuildCommand` 从 `npm run ...` 改为 `pnpm run ...`。
  - README 命令全部改为 pnpm，并说明 pnpm 12 的脚本审批约定。
  - 通过 `pnpm approve-builds esbuild` 放行 esbuild 安装脚本，生成 `pnpm-workspace.yaml` 的 `allowBuilds: { esbuild: true }`。
- 文件变更：
  - 修改：`tauri-app/tauri-demo/package.json`、`tauri-app/tauri-demo/src-tauri/tauri.conf.json`、`tauri-app/tauri-demo/README.md`
  - 新增：`tauri-app/tauri-demo/pnpm-lock.yaml`、`tauri-app/tauri-demo/pnpm-workspace.yaml`
  - 删除：`tauri-app/tauri-demo/package-lock.json`（npm 产物，改由 pnpm-lock.yaml 取代）
  - 重命名或移动：无
- 重要方法与符号变更：构建入口从 npm 脚本改为 pnpm 脚本；无 Rust/前端业务符号变化。
- 验证结果：
  - `pnpm install`：通过；首次因 `ERR_PNPM_IGNORED_BUILDS`（esbuild 脚本被拦截）报错，放行后重装成功。
  - `pnpm run build`：通过（vue-tsc + vite build）。
  - `cargo build --manifest-path src-tauri/Cargo.toml`：通过，未受包管理器切换影响。
- 遗留问题：未运行 `pnpm run tauri dev` 做 GUI 交互验收。

## 2026-11-27 验证 tauri-demo 打包 unpacked exe

- 任务目标：回答如何打包 Tauri 2 的 unpacked exe，并实测输出路径。
- 结论：官方文档推荐 `pnpm tauri build --no-bundle`，跳过 NSIS/MSI 打包，只产出裸 exe；前端资源由 `generate_context!` 编译期嵌入，单文件可运行。
- 实测结果：
  - 命令：`pnpm tauri build --no-bundle`（在新 shell 中继承用户级 `CARGO_TARGET_DIR=F:/deps/cargo-target` 后执行）。
  - 输出：`F:\deps\cargo-target\release\tauri-demo-app.exe`，8.5 MB；未生成 `bundle/` 目录。
  - `release` 目录总占用约 1.2 GB（Cargo 构建产物，共享 target 内）。
- 验证结果：构建成功，退出码 0；对应官方 `distribute` 文档说明 `--no-bundle` 为无打包构建方式。
- 遗留问题：未在有/无 WebView2 Runtime 的目标机器上实测运行。

## 2026-11-27 package.json 增加 unpacked 脚本（及撤销 cross-env 误改）

- 任务目标：把 unpacked exe 打包命令写进 package.json。
- 完成内容：
  - 新增脚本 `tauri:unpacked: "tauri build --no-bundle"`。
  - 中途误加 `cross-env` 到脚本与 devDependencies，理由是旧 Bash 会话未继承用户级 `CARGO_TARGET_DIR` 导致一次构建落到项目内；用户指出那只是"没开新会话"，非配置问题，已全部撤销。
  - 移除 cross-env 并同步 pnpm lockfile。
  - 清理误生成到 `src-tauri/target` 的 1.2 GB 构建产物。
- 文件变更：
  - 修改：`tauri-app/tauri-demo/package.json`（新增 tauri:unpacked；最终无 cross-env）
  - 修改：`tauri-app/tauri-demo/pnpm-lock.yaml`（同步依赖移除）
  - 删除：`tauri-app/tauri-demo/src-tauri/target/`（误生成产物，已清理）
- 重要方法与符号变更：无业务代码变化；新增 npm script `tauri:unpacked`。
- 验证结果：`pnpm install` 同步依赖通过；`pnpm run tauri:unpacked` 在旧会话中曾因环境变量未继承而落到项目 target（已清理），新会话中 `--no-bundle` 构建此前已验证输出至 `F:/deps/cargo-target/release/`。
- 遗留问题：无。

## 2026-11-27 改用全局 CARGO_TARGET_DIR 共享 target

- 任务目标：用户选择方案 2——用全局环境变量让所有 Rust/Tauri 项目共享一个 target 目录，替代按项目隔离的 `F:/deps/cargo-target/tauri-demo`。
- 完成内容：
  - 设置用户级环境变量 `CARGO_TARGET_DIR=F:/deps/cargo-target`（原用户级/系统级均未设置）。
  - 删除项目级 `tauri-demo/.cargo/config.toml` 及空目录 `.cargo`，避免被环境变量覆盖后误导。
  - README 更新为"target 由全局环境变量控制"。
  - 删除旧的隔离构建目录 `F:/deps/cargo-target/tauri-demo`（1.9 GB，已确认含 `CACHEDIR.TAG`/`.rustc_info.json`/`debug/` 等 Cargo 产物标记）。
- 文件变更：
  - 修改：`tauri-app/tauri-demo/README.md`
  - 删除：`tauri-app/tauri-demo/.cargo/config.toml`、`F:/deps/cargo-target/tauri-demo/`（构建产物）
  - 新增：无
  - 重命名或移动：无
- 重要方法与符号变更：无业务代码变化；构建产物位置由项目级配置改为用户级环境变量。
- 验证结果：
  - `pwsh` 新 shell 读取用户级变量后 `cargo build` 通过，产物落在 `F:/deps/cargo-target/debug/tauri-demo-app.exe`。
  - 共享 target 目录清理后 1.9 GB；项目内无 `target/`。
  - 旧隔离目录已删除。
- 遗留问题：
  - 已有 GUI 项目（todo-nsh、dx_app、dx_desk、eg-app）未做迁移，它们本地 target 仍在原项目目录；若要释放空间需后续单独处理。
  - 新 shell/新进程才会继承用户级环境变量；已运行的终端需重启。

## 2026-11-27 测量 tauri-demo 磁盘占用

- 任务目标：确认 tauri-demo 项目及外置 target 的实际体积。
- 结论（实测）：项目目录 83 MB，其中 `node_modules` 82 MB、`dist` 70 KB、`src-tauri/icons` 354 KB；源码文件 19 个。Cargo 构建产物外置于 `F:/deps/cargo-target/tauri-demo`，约 1.9 GB，不计入项目目录。
- 验证结果：`du -sh` 与分项 `du -sh` 实测；无构建/测试。

## 2026-11-27 TermLauncher：WPF → Tauri 2 完整移植

- 任务目标：以 `F:\vsProj\CsharpProj\MyApp\TermLauncher`（WPF + Core/Infrastructure）为依据，在 `F:\rust-proj\tauri-app\TermLauncher` 新建 Tauri 2 + Rust + Vue 3 + TypeScript 桌面应用，完整迁移工作区管理与 Windows Terminal 多 Tab 启动能力。
- 完成内容：
  - 分析原项目（6 个 .NET 项目、WPF 4 个界面区域、Core/Infrastructure 业务、54 个原测试、配置格式），整理 37 项 WPF 功能映射（见新项目 `docs/migration.md`）。
  - 新建项目：`create-tauri-app`（Vue-TS）生成 Tauri 2.12 / Vue 3.5 / Vite 8 / TS 6；pnpm + Cargo；生成全套图标；窗口 1440×900、CSP、NSIS 打包、仅 `core:default` + `dialog:default` 权限。
  - Rust：拆分独立 `term launcher-core`（模型、宽松 JSON、默认配置、版本迁移、备份/原子写、校验、EncodedCommand、cmd 初始化、wt 参数、wt/Shell 定位、进程等待、启动编排、日志）；Tauri 层提供 14 个 Command 与 `log-entry` 事件，启动/保存放入 `spawn_blocking`。
  - 前端：Pinia（app/logs）、三视图（工作区/设置/日志）+ 编辑弹窗 + 启动结果弹窗；Tailwind 4 + Element Plus + Lucide；深浅主题、Ctrl+S、导入/导出/打开数据目录、迁移提示。
  - 数据：新目录 `%APPDATA%\TermLauncher-Tauri`；首次启动只读迁移 `%APPDATA%\TermLauncher\config.json`，失败回退默认配置并提示。
  - 文档：README、docs/migration.md、docs/architecture.md、docs/project_structure.md、worklog.md。
- 文件变更（主要）：
  - 新增：`tauri-app/TermLauncher/src-tauri/core/**`（领域 crate）、`src-tauri/src/{lib,state,api}.rs`、`src/**`（Vue 应用与测试）、`src-tauri/tauri.conf.json`、`capabilities/default.json`、`icons/icon.svg`、`docs/*.md`、`README.md`、`worklog.md`。
  - 修改：`package.json`、`vite.config.ts`、`index.html`、`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json`。
  - 删除：脚手架占位图 `src/assets/vue.svg`、`public/tauri.svg`、`public/vite.svg`。
  - 重命名或移动：无。
  - 另同步更新工作区 `AGENTS.md`、`.agents/docs/environment.md` 的 Rust 版本为 1.100.0（实测）。
- 重要方法与符号：`WorkspaceService::start_core`、`powershell::encode_init_script`、`build_wt_arguments`、`ConfigStore::{load,save,import,export}`、`lenient::normalize_json`、`WorkspaceValidator`、`Logger` + `LogSink`、前端 `fromDraft/splitTags/dedupeEnvironmentVariables`。
- 验证结果：
  - `cargo test -p termlauncher-core`：62 passed / 0 failed。
  - `pnpm test`（Vitest）：13 passed。
  - `pnpm typecheck`、`pnpm build`：通过。
  - `cargo fmt --all`：已执行；`cargo clippy --workspace --all-targets -- -D warnings`：通过。
  - `pnpm tauri build`：通过（首次 3m11s；修复 `structuredClone` 后重建 1m52s）。最终 release 程序 `F:\deps\cargo-target\release\termlauncher.exe`（5,197,312 字节）；NSIS 安装包 `F:\deps\cargo-target\release\bundle\nsis\TermLauncher_1.0.0_x64-setup.exe`（1,863,987 字节）。
  - 修复运行时问题 `structuredClone` 无法克隆 Vue Proxy（改为 JSON 深拷贝）后重新执行前端 typecheck/test/build，并重新打包。
- 遗留问题：
  - 未做 GUI 人工点测、未真实启动 Windows Terminal（按任务要求不自动启动应用/外部程序）。
  - 原独立 CLI 入口未移植；导入/导出/整体校验能力已并入 GUI。
  - 前端全量引入 Element Plus，JS 约 1.04 MB（gzip 334 KB），后续可按需引入与代码分割优化。

## 2026-11-27 TermLauncher：调试控制台设置 + Element Plus 组件统一

- 任务目标：在设置页增加“显示控制台窗口”并实时输出后端日志；把 GUI 中可替换的控件统一为 Element Plus。
- 完成内容：
  - 配置新增 `showConsole`（缺省 false，向后兼容），默认配置/导入导出/保存链路携带。
  - 新增 `core/src/console.rs`（AllocConsole/FreeConsole/WriteConsoleW）；Logger 同步输出，启动与保存时应用，开启后输出提示行。
  - Element Plus 替换：侧栏 `el-menu`、主题 `el-button`、横幅 `el-alert`、卡片 `el-card`、表单 `el-form/el-form-item`、状态 `el-tag`、空状态 `el-empty`、启动结果 `el-timeline/el-collapse`；日志行保留控制台式自绘。
  - 所有 `el-form` 增加 `@submit.prevent`，避免回车提交导致 WebView 刷新。
- 文件变更：
  - 新增：`tauri-app/TermLauncher/src-tauri/core/src/console.rs`。
  - 修改：core 的 `models/logging/service/lib/Cargo.toml/config/{defaults,store,migrator}`、`validation` 测试、`src-tauri/src/state.rs`；前端 `types.ts`、`App.vue`、`SettingsView/WorkspaceListView/LogsView`、`WorkspaceEditDialog/LaunchResultDialog`、`style.css`、`workspaceDraft.test.ts`；README 与 `docs/*`。
  - 删除：无。重命名或移动：无。
- 重要方法与符号：`WorkspaceConfig.show_console`、`ConsoleOutput::{set_visible, write_line}`、`Logger::set_console_visible`、`WorkspaceService::save_config`（应用日志级别与控制台）、前端 `statusTagType`。
- 验证结果：
  - `cargo test -p termlauncher-core`：63 passed / 0 failed。
  - `pnpm test`：13 passed；`pnpm typecheck`、`pnpm build`：通过。
  - `cargo fmt --all`、`cargo clippy --workspace --all-targets -- -D warnings`：通过。
  - `pnpm tauri build`：通过（1m58s）。release `F:\deps\cargo-target\release\termlauncher.exe`（5,198,336 字节）；NSIS `TermLauncher_1.0.0_x64-setup.exe`（1,865,132 字节）。
- 遗留问题：未做 GUI 人工点测，控制台窗口实际显示效果待用户授权后验证。

## 2026-11-27 分析 rust-study/klee 项目用途

- 任务目标：确认 `F:\rust-proj\rust-study\klee` 项目的用途与内容。
- 结论（实测）：Rust 入门学习/练习项目，非 LLVM/KLEE 符号执行工具，无业务产品功能。
- 完成内容：
  - 读取两级 `Cargo.toml`：workspace `resolver = "2"`，成员 crate `klee`，edition 2021，唯一依赖 `rand 0.8.5`。
  - 通读 `src/`：`main.rs` 为練習入口，当前只调用 `trait_fun::trait_main()`；`basic.rs` 分出 `struct_fun`（struct 实例化/更新语法/method/Option）、`trait_fun`（自定义 trait `Summary` + `NewsArticle` 实现 + 泛型 `Point<T>`）、`file_opera`（`File::open`/错误处理/读取到 String）、`macon`（`print_result!` 宏 + `stringify!`），均带 `#[allow(dead_code)]` 教学标记。
  - 通读 `tests/`：4 个测试文件覆盖字符串反转、Display/Binary fmt 实现、猜数字游戏（rand + stdin + Ordering）。
- 文件变更：无（纯只读分析，未修改任何文件）。
- 重要方法与符号变更：无。
- 验证结果：仅文件读取与目录扫描；未执行 cargo build/test。
- 遗留问题：无。

## 2026-11-27 安装 sccache 并配置全局 rustc-wrapper

- 任务目标：安装 sccache 并在 Cargo 全局配置中启用 `rustc-wrapper = "sccache"`。
- 完成内容：
  - 探测确认 scoop 可用（`D:\scoop\shims\scoop`）、`CARGO_HOME=F:\deps\.cargo`、该目录下 `config.toml` 已存在（含 rsproxy-sparse 镜像源与 registry 配置）。
  - 通过 `scoop install sccache` 安装 sccache 0.20.1，验证 `sccache --version` 输出 `sccache 0.20.1`。
  - 执行 `sccache --start-server` 启动常驻服务端（监听 127.0.0.1:4226）。
  - 在 `F:\deps\.cargo\config.toml` 的 `[net]` 段前追加 `[build]\nrustc-wrapper = "sccache"`，保留原有镜像源与 registry 配置不变。
  - 用 `.ai-workspace/temp/` 下的临时 lib crate 验证：`cargo build --release` 首次 miss，`cargo clean` 后再次构建 hit，sccache 统计 Cache hits rate 50%（1 hit / 1 miss），确认全局配置生效。
  - 任务结束后删除临时验证 crate。
- 文件变更：
  - 新增：无
  - 修改：`F:\deps\.cargo\config.toml`（追加 `[build]` 段，`rustc-wrapper = "sccache"`）
  - 删除：`.ai-workspace/temp/sccache-verify/`、`.ai-workspace/temp/sccache-verify-lib/`（一次性验证用 crate）
  - 重命名或移动：无
- 重要方法与符号变更：无业务代码；Cargo 全局配置新增 `[build].rustc-wrapper`。
- 验证结果：
  - `sccache --version`：0.20.1。
  - `sccache --start-server`：成功，监听 127.0.0.1:4226。
  - 临时 lib crate release 构建两次（中间 `cargo clean`）：`sccache --show-stats` 显示 Cache hits 1 / Cache misses 1 / 命中率 50%，配置生效。
  - 注意：`cargo clean` 首次对当前 workspace 执行时清理了 12.4 GiB 历史构建产物（非本任务产生），属可逆的构建缓存，未影响用户源码。
- 遗留问题：增量编译与 bin crate 的调用不可缓存（sccache 预期行为），release/lib 构建可稳定命中。

## 2026-11-27 实现 JSON → TOML 转换工具（Core / CLI / WASM / Web）

- 任务目标：在当前 Rust 工作区内新增独立功能子项目，提供共享 Core、CLI、WASM 和浏览器前端示例，实现 JSON → TOML 转换。
- 完成内容：
  - 确认当前工作区无根 `Cargo.toml`，按“独立功能子项目、不重构现有仓库”的原则新增 `json-to-toml/` 独立 workspace（`resolver = "2"`，edition 2021，workspace 共享依赖与 release profile）。
  - 实现 `crates/json-to-toml-core`：严格/兼容双模式、`json_to_toml`、`json_to_toml_with_mode`、`value_to_toml`、`value_to_toml_with_mode`、文件转换 API，结构化 `ConvertError` / `IncompatibleKind`；输出经 `toml::Value` 再解析校验；提供中文/转义/数组表/空对象/越界整数/null 等测试。
  - 实现 `crates/json-to-toml-cli`：二进制 `json2toml`，clap 参数解析，支持文件/stdin/stdout、输出文件、`--force`、`--quiet`、`--mode`、`--strict`、`--compatible`、help/version；错误写入 stderr，非必要输出不进 stdout。
  - 实现 `crates/json-to-toml-wasm`：`wasm-bindgen` 导出 `jsonToToml`、`jsonToTomlCompatible`、`init`；错误转为可读 `JsValue`；panic hook；CLI/Core/WASM 共用 Core。
  - 构建 WASM 发布产物：`dist-wasm/web` 与 `dist-wasm/bundler`，两者 `.wasm` 约 201 KB；生成 JS 与 `.d.ts`。
  - 实现 `web/` Vite + TypeScript 最小前端示例：JSON 输入、TOML 输出、转换、复制、清空、示例、兼容模式、错误显示、WASM 初始化状态；通过 `vite-plugin-wasm` 加载 bundler 产物，转换完全在浏览器本地执行。
  - 编写 `README.md`，覆盖架构、Rust API、CLI、WASM 构建、JS/Vite 集成、兼容性、错误处理、已知限制。
- 文件变更：
  - 新增：`json-to-toml/Cargo.toml`、`Cargo.lock`、`.gitignore`、`README.md`、`examples/sample.json`。
  - 新增：`crates/json-to-toml-core/{Cargo.toml,src/lib.rs,tests/conversion.rs}`。
  - 新增：`crates/json-to-toml-cli/{Cargo.toml,src/main.rs,tests/cli.rs}`。
  - 新增：`crates/json-to-toml-wasm/{Cargo.toml,src/lib.rs}`。
  - 新增：`dist-wasm/web/**`、`dist-wasm/bundler/**`（wasm-pack release 产物）。
  - 新增：`web/{package.json,package-lock.json,tsconfig.json,vite.config.ts,index.html,src/converter.ts,src/main.ts,src/style.css,tests/converter.test.ts}` 与 `web/dist/**`（生产构建产物）。
  - 修改：无（未修改工作区既有源码/文档；本次仅新增子项目文件）。
  - 删除：无。
  - 重命名或移动：无。
- 重要方法与符号变更：`ConvertMode::{Strict,Compatible}`、`ConvertError::{InvalidJson,Incompatible,Render}`、`IncompatibleKind::{Null,InvalidKey,IntegerOutOfRange,NonFiniteNumber,TopLevelNotObject}`、`json_to_toml`、`json_to_toml_with_mode`、`value_to_toml`、`value_to_toml_with_mode`、`json_file_to_toml_file_with_mode`；CLI `Args` / `ModeArg` / `resolve_mode` / `read_input`；WASM `jsonToToml`、`jsonToTomlCompatible`、`init`；前端 `loadConverter`、`convertJson`。
- 验证结果：
  - `cargo fmt --all -- --check`、`cargo test --workspace`、`cargo clippy --workspace --all-targets -- -D warnings`：通过。
  - Rust 测试：Core 5 unit + 13 integration + 1 doc；WASM 1 unit；CLI 5 unit + 10 integration；全部通过。
  - `cargo build -p json2toml --release`、`cargo build -p json-to-toml-core --release`、`cargo build -p json-to-toml-wasm --target wasm32-unknown-unknown --release`：通过。
  - 真实 CLI 转换：`F:\deps\cargo-target\release\json2toml.exe examples/sample.json --stdout` 输出正确中文、嵌套表与对象数组。
  - `wasm-pack build --target web --release` 与 `--target bundler --release`：通过。
  - 前端：`npm test`（3 passed）、`npx tsc --noEmit`、`npm run build`：通过；生产产物包含 `.wasm` 204.92 kB（gzip 93.28 kB）。
  - 浏览器实测（Vite preview + in-app browser）：WASM 初始化显示“WASM 已就绪”；示例 JSON 点击转换得到正确 TOML；输入 `{"a":null}` 严格模式显示错误 `at 'a': TOML has no null type; use compatible mode to omit this entry`，输出为空。
- 遗留问题：
  - 未生成 `nodejs` 目标，仅实现并验证 `web` 与 `bundler`。
  - 未单独运行 `wasm-opt`，体积优化使用 release profile 与 wasm-pack 自带优化流程。
  - pnpm 12.18.0 在当前目录层级解析工作区策略失败，前端示例改用 npm；已如实写入 README。

## 2026-11-27 移动 json-to-toml 到 klee 子项目

- 任务目标：将已完成的 `json-to-toml` 从 `F:\rust-proj\rust-workspace\json-to-toml` 移动到 `F:\rust-proj\rust-study\klee\json-to-toml`，作为 klee 项目的子项目。
- 完成内容：
  - 检查源目录存在、目标目录不存在；直接 `mv` 因 Windows 目录占用失败。
  - 用 `cp -a` 完整复制目录树到目标；源文件数与目标文件数均为 1115，`find` 文件清单与 `diff -qr` 内容比较均一致。
  - 停止仍占用源 `web` 目录的 Vite preview 进程（PID 54112 / 52868），删除源目录；确认源路径不存在、目标路径存在。
  - 在新位置执行 `cargo test --workspace` 与 `cargo clippy --workspace --all-targets -- -D warnings`，均通过（Rust 测试 5+13+1+5+10 全部通过）。
- 文件变更：
  - 新增：`F:\rust-proj\rust-study\klee\json-to-toml/**`（完整子项目，包含 Cargo、Core/CLI/WASM 源码、测试、WASM 产物、前端示例与前端构建产物）。
  - 删除：`F:\rust-proj\rust-workspace\json-to-toml/**`（已完成复制核对后删除）。
  - 修改：无。
  - 重命名或移动：`F:\rust-proj\rust-workspace\json-to-toml` → `F:\rust-proj\rust-study\klee\json-to-toml`（原因：用户要求作为 klee 子项目）。
- 重要方法与符号变更：无代码符号变化。
- 验证结果：文件清单一致（1115 个文件）、内容逐文件一致；新位置 Rust 测试与 Clippy 通过。
  - 遗留问题：前端 `node_modules` 随项目一起复制；如需减小项目体积可后续单独删除并在 `web/` 重新安装依赖。

## 2026-11-27 将 klee 调整为根 workspace 并接入 json-to-toml crates

- 任务目标：按用户纠正，将 `F:\rust-proj\rust-study\klee` 作为唯一 Cargo workspace 根；`json-to-toml` 不再保留嵌套 workspace。
- 完成内容：
  - 将 `json-to-toml/crates/json-to-toml-{core,cli,wasm}` 移动到 klee 根目录下的 `crates/`。
  - 更新根 `Cargo.toml`：workspace members 为 `["klee", "crates/*"]`，并合并共享 package/dependencies/release profile 配置；删除 `json-to-toml/Cargo.toml` 与 `json-to-toml/Cargo.lock`。
  - 更新 `json-to-toml/README.md`：说明 klee 是 workspace 根、三个 crate 位于根 `crates/`；Rust/WASM 命令均从 klee 根执行；wasm-pack `--out-dir` 改用绝对路径。
  - 修正原有 klee 练习代码中的 `unused variable`：`test_file` → `_test_file`；将 `rand` 从普通依赖改为 dev-dependency（测试使用）。
  - `cargo fmt --all` 同步格式化了 klee 原有源码/测试；属于格式调整。
  - 从 klee 根用绝对路径重建 `json-to-toml/dist-wasm/{bundler,web}`；清理 wasm-pack 误建的 `crates/json-to-toml` 空目录，避免 `crates/*` glob 误识别。
- 文件变更：
  - 修改：`F:\rust-proj\rust-study\klee\Cargo.toml`、`klee/Cargo.toml`、`klee/src/basic/file_opera.rs` 及 `cargo fmt` 涉及的原 klee 源码/测试、`json-to-toml/README.md`、`Cargo.lock`（cargo 自动生成/更新）。
  - 删除：`json-to-toml/Cargo.toml`、`json-to-toml/Cargo.lock`、`crates/json-to-toml/`（wasm-pack 误建的无 manifest 目录）。
  - 重命名或移动：`json-to-toml/crates/json-to-toml-core` → `crates/json-to-toml-core`；`json-to-toml/crates/json-to-toml-cli` → `crates/json-to-toml-cli`；`json-to-toml/crates/json-to-toml-wasm` → `crates/json-to-toml-wasm`。
  - 新增：无（除 cargo 重新生成的锁文件变化外）。
- 重要方法与符号变更：无业务符号变化；`test_file` 改为 `_test_file` 仅为消除未使用变量警告。
- 验证结果：
  - `cargo check --workspace --all-targets`：通过。
  - `cargo test --workspace`：通过；含 Core 5+13+1、CLI 5+10、WASM 1、klee 原有测试 4，全部通过。
  - `cargo clippy --workspace --all-targets -- -D warnings`：通过。
  - `cargo build -p json2toml --release`、`cargo build -p json-to-toml-wasm --target wasm32-unknown-unknown --release`：通过。
  - `wasm-pack build crates/json-to-toml-wasm --target bundler|web --release` 使用绝对路径输出：通过。
- 遗留问题：无。

## 2026-11-27 json-to-toml web 前端改为 pnpm + Vue 3 + Vite 8 + Element Plus + Tailwind 4 + SCSS

- 任务目标：按用户要求将 `json-to-toml/web` 示例改为 pnpm，并使用 Vite 8、Element Plus、Tailwind CSS 4、SCSS。
- 完成内容：
  - 将 `package.json` 改为 Vue 3 + Vite 8 + Element Plus 2 + Tailwind CSS 4 + SCSS 依赖组合，声明 `packageManager: pnpm@12.18.0`；删除旧的 `package-lock.json`。
  - 新增 `pnpm-lock.yaml` 与 `pnpm-workspace.yaml`；`allowBuilds` 放行 `esbuild` 和 `@parcel/watcher`，解决 pnpm 12 的 `ERR_PNPM_IGNORED_BUILDS`。
  - 更新 `vite.config.ts`：加入 `@vitejs/plugin-vue`、`@tailwindcss/vite`、`vite-plugin-wasm`，并从 `vitest/config` 导入 `defineConfig` 以支持 `test` 字段。
  - 新增 `src/App.vue`：Vue SFC UI，使用 Element Plus 的 `ElCard/ElButton/ElCheckbox/ElInput/ElRow/ElCol/ElTag/ElAlert/ElMessage` 和 Tailwind 工具类；保留 JSON 输入、TOML 输出、转换、复制、清空、示例、兼容模式、错误提示与 WASM 初始化状态。
  - 将 `src/main.ts` 改为 Vue 应用入口并加载 Element Plus CSS、Tailwind 4 CSS 与 SCSS。
  - 将全局样式改为 `src/style.scss`，Tailwind 4 入口单独放 `src/tailwind.css`，避免 Sass 处理 Tailwind 的 `@theme` 语法。
  - 更新 `README.md`：前端技术栈、pnpm 命令、依赖放行说明与构建已知提示。
- 文件变更：
  - 新增：`web/src/App.vue`、`web/src/tailwind.css`、`web/public/icon.svg`、`web/pnpm-lock.yaml`、`web/pnpm-workspace.yaml`。
  - 修改：`web/package.json`、`web/vite.config.ts`、`web/tsconfig.json`、`web/src/main.ts`、`web/src/style.scss`（由 `style.css` 改名并改写）、`web/index.html`、`json-to-toml/README.md`、`.agents/memory/known-issues.md`。
  - 删除：`web/package-lock.json`、`web/src/style.css`。
  - 重命名或移动：`web/src/style.css` → `web/src/style.scss`。
- 重要方法与符号变更：`App.vue` 中新增 `input`、`output`、`compatible`、`errorMessage`、`initStatus`、`wasmReady` 状态以及 `runConvert`、`copyOutput`、`clearInput`、`loadSample`；`converter.ts` 的 `loadConverter` / `convertJson` 保持不变。
- 验证结果：
  - `pnpm install --no-frozen-lockfile`：通过。
  - `pnpm test`：3 passed。
  - `pnpm run build`（包含 `vue-tsc --noEmit`）：通过，Vite 8.4.0；产物包含 wasm 204.91 kB（gzip 93.95 kB）。
  - 浏览器实测：WASM 显示“已就绪”；示例 JSON 转换输出正确 TOML；`{"a":null}` 严格模式通过 Element Plus `ElAlert` 显示错误，输出为空。
  - 遗留问题：生产构建提示 JS chunk 994 kB 超过 500 kB（Element Plus 全量注册），功能不受影响；后续可按需引入 Element Plus 或拆包优化。

## 2026-11-27 klee crate 改名为 textkit 并改造为文本处理 CLI

- 任务目标：将 `F:\rust-proj\rust-study\klee\klee` 改为正式名字 `textkit`，并改造成小型 CLI 工具。
- 完成内容：
  - 将 `klee/` crate 目录改名为 `textkit/`，删除旧练习模块与测试，保留 workspace 根不变。
  - 更新根 `Cargo.toml` workspace member：`klee` → `textkit`。
  - 实现 `textkit` CLI：4 个子命令 `reverse`、`count`、`slug`、`bytes`；支持位置文本参数、`--input`、`--output`、`--force`、`--json`、stdin/stdout、UTF-8 输入。
  - 核心逻辑集中在 `src/lib.rs`：`reverse` 使用 unicode-segmentation 按 grapheme cluster 反转；`count` 统计 chars/words/lines；`slug` 生成小写 ASCII slug；`byte_frequencies` 统计 UTF-8 字节频率。
  - 新增 `textkit/README.md` 与 10 个 CLI 集成测试；核心库 4 个单元测试。
- 文件变更：
  - 新增：`textkit/src/lib.rs`、`textkit/src/main.rs`、`textkit/tests/cli.rs`、`textkit/README.md`。
  - 修改：`Cargo.toml`（workspace member）、根 `Cargo.lock`（依赖更新）、全 workspace `cargo fmt` 相关格式。
  - 删除：`textkit/src/basic.rs`、`textkit/src/basic/*`、`textkit/tests/*`、旧 `textkit/Cargo.lock`。
  - 重命名或移动：`klee/` → `textkit/`。
- 重要方法与符号变更：`reverse`、`count`、`slug`、`byte_frequencies`、`TextStats`、`Args`、`Command::{Reverse,Count,Slug,Bytes}`、`read_input`、`write_output`。
- 验证结果：
  - `cargo fmt --all`、`cargo test --workspace`、`cargo clippy --workspace --all-targets -- -D warnings`：通过。
  - `cargo build -p textkit --release`：通过。
  - 发布版冒烟：`textkit reverse Hello` → `olleH`；stdin `count` → `chars: 12 / words: 2 / lines: 1`；`slug` 与 `bytes` 输出正确；`--version` 输出 `textkit 0.1.0`。
- 遗留问题：无。

## 2026-11-28 textkit 增加大文件 MD5 命令

- 任务目标：给 `textkit` 增加获取文件 MD5 的命令，并优化 4 GiB 以上大文件的处理速度。
- 完成内容：
  - 新增 `md5-file <FILE>` 子命令：stdout 输出 MD5；`--stats` 将字节数、耗时、吞吐、处理模式输出到 stderr；`--json` 输出结构化 JSON。
  - 核心库新增 `FileMd5` 与 `md5_file`：小于 32 MiB 使用 1 MiB 缓冲流式读取；大于等于 32 MiB 使用 `memmap2` 映射并按 1 MiB 分块增量哈希，减少大文件读取时的用户态/内核态复制。
  - 新增 `md-5`、`memmap2` workspace 依赖与 textkit 依赖；补充核心测试与 CLI 测试（普通 digest、stats、json 输出）。
  - 更新 `textkit/README.md`：新增命令说明、性能策略与 `--stats` 输出位置说明。
- 文件变更：
  - 修改：`klee/Cargo.toml`、`klee/textkit/Cargo.toml`、`klee/textkit/src/lib.rs`、`klee/textkit/src/main.rs`、`klee/textkit/tests/cli.rs`、`klee/textkit/README.md`、`klee/Cargo.lock`。
  - 新增：无。
  - 删除：无。
  - 重命名或移动：无。
- 重要方法与符号变更：`FileMd5 { digest, bytes, elapsed, mmap }`、`md5_file`、`Command::Md5File`、`run_md5_file`、`MD5_STREAM_THRESHOLD`、`MD5_STREAM_BUF`。
- 验证结果：
  - `cargo fmt --all`、`cargo test --workspace`、`cargo clippy --workspace --all-targets -- -D warnings`：通过。
  - `cargo build -p textkit --release`：通过。
  - 小文件真实测试：`textkit md5-file hello.txt` → `5d41402abc4b2a76b9719d911017c592`，`--stats` 显示 `mode: stream`。
  - 64 MiB 大文件真实测试：`mode: mmap`，`elapsed: 0.113s`，吞吐约 `568.3 MiB/s`。
  - 临时测试文件已删除。
- 遗留问题：未实际生成并测试 4 GiB 文件；32 MiB 阈值与 1 MiB 分块大小可在后续按基准结果调整。

## 2026-11-28 textkit md5-file 默认输出耗时

- 任务目标：`textkit md5-file` 默认显示读取/哈希耗时，且长期保留（用户明确要求不要去掉）。
- 完成内容：
  - `run_md5_file` 默认在 stderr 输出一行 `elapsed: X.XXXs (mode, X.X MiB/s)`；`--stats` 仍输出完整统计（file/bytes/mode/elapsed/throughput）。
  - stdout 保持只输出 MD5，不污染管道；新增默认耗时输出的 CLI 测试；更新 README 说明。
- 文件变更：
  - 修改：`klee/textkit/src/main.rs`、`klee/textkit/tests/cli.rs`、`klee/textkit/README.md`。
  - 新增/删除/重命名：无。
- 重要方法与符号变更：`run_md5_file` 增加默认 stderr 耗时输出分支。
- 验证结果：
  - `cargo fmt --all`、`cargo test --workspace`（14 个 textkit CLI 测试全过）、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo build -p textkit --release`：通过。
  - 真实文件实测：`textkit md5-file D:\GPT-SoVITS-v4-20250422fix.7z` → MD5 `7f608776a6c2a53f3956905621752048`，`elapsed: 15.451s (mmap, 464.3 MiB/s)`。
- 遗留问题：无。

## 2026-11-28 — 升级 AI 工作区至 gen-skill 1.1.7

- 任务目标：按 `/upgrade-ai-workspace` 流程，把工作区从 1.1.5 增量同步到 gen-skill 1.1.7，补齐 v1.1.6 / v1.1.7 规则，不覆盖用户已有 skills / docs / worklog / known-issues。
- 完成内容：
  - 对照 gen-skill `docs/changelog.md`：v1.1.6 新增 session-handoff command 与规则七；v1.1.7 重写规则二为“持续记录坑与长期知识”、新增记忆根解析 / MEMORY.md 分工 / setup-projects 结构调整；当前项目无 `projects/` 目录，记忆根保持 `.agents/memory/`。
  - `AGENTS.md`：版本行 1.1.5 → 1.1.7；规则二替换为 v1.1.7 原文与全部条款；新增规则七（会话交接，引用 `.agents/commands/session-handoff.md`）。
  - 补齐 `.agents/commands/session-handoff.md`（v1.1.7 模板：检查模式、交接流程、记忆根解析、current-task.md 格式、记忆文件分工、长期记忆写入规则、新 Session 恢复规则）。
  - 将项目中的 v1.1.5 版 `.agents/commands/setup-projects.md`（STATUS.md 结构）按 v1.1.7 增量改写为 `projects/<标识>/{current-task.md,MEMORY.md,known-issues.md}` 结构，含 STATUS.md 迁移步骤；未创建 `projects/` 目录，未迁移任何用户记忆。
- 文件变更：
  - 新增：`.agents/commands/session-handoff.md`（长会话交接与长期记忆检查 command）。
  - 修改：`AGENTS.md`（版本行 + 规则二 + 新增规则七）；`.agents/commands/setup-projects.md`（对齐 v1.1.7 记忆结构与迁移流程）；`.agents/memory/worklog.md`（追加本记录）。
  - 删除：无。
  - 重命名或移动：无。
- 重要方法与符号变更：无业务代码；`AGENTS.md` 强制规则由六条增至七条；规则二标题改为“持续记录坑与长期知识（known-issues.md / MEMORY.md）”，新增记忆根解析、读写顺序、分工、写入门槛、查重更新、位置模糊处理条款；新增规则七“会话交接”。
- 验证结果：
  - `head -1 AGENTS.md`：`AI Workspace Version: 1.1.7`，等于 gen-skill frontmatter version 1.1.7。
  - `grep '^### 规则' AGENTS.md`：规则一至规则七共 7 条，序号连续、无重复。
  - 关键引用检查：`session-handoff.md`、`setup-projects.md`、`artifact_guide.md`、`environment.md`、`git_guide.md`、`worklog.md`、`known-issues.md`、`INDEX.md` 均存在；`projects/` 不存在，符合未启用多项目结构的预期。
  - worklog 574 行，未超过 1000 行归档阈值。
  - 未执行构建 / 测试（本次仅修改 AI 工作区文档，无代码变更）。
- 遗留问题：无。

## 2026-11-30 klee 新增 sql-tools 与 qr-tools 两个 WASM 示例（前端做不了的能力）

- 任务目标：按用户确认的推荐方案，为 klee workspace 增加"前端 JS 做不了、依赖 Rust 生态"的 WASM 功能示例：SQL 多方言格式化/校验器与二维码生成/识别器，沿用 json-to-toml 的 core + wasm + web 分层。
- 完成内容：
  - 新增 `crates/sql-tools-core`（sqlparser 0.64 校验 + sqlformat 0.5 排版，SqlDialect 五方言，错误含行列位置）、`crates/sql-tools-wasm`（导出 init/formatSql/validateSql）。
  - 新增 `crates/qr-tools-core`（qrcode 0.15 生成 SVG/PNG/base64 + rqrr 0.11 图片识别 + image 0.25 解码 png/jpeg/bmp/gif）、`crates/qr-tools-wasm`（导出 init/generateQrSvg/generateQrPngBase64/decodeQr）。
  - klee 根 `Cargo.toml` workspace.dependencies 增加 sql-tools-core/qr-tools-core 路径依赖与 sqlparser/sqlformat/qrcode/rqrr/image/base64。
  - 新增 `sql-tools/` 与 `qr-tools/` 目录：dist-wasm（web + bundler 产物）与 Vite + Vue 3 + TS 前端示例（SQL：方言/缩进/大写选项、格式化、校验、复制；QR：SVG+PNG 预览、纠错等级、图片上传本地识别），各含 adapter 测试与真实 wasm 集成测试。
  - 编写两份 README（API、构建命令、已知行为）。
- 文件变更：
  - 新增：`klee/crates/{sql-tools-core,sql-tools-wasm,qr-tools-core,qr-tools-wasm}` 四个 crate；`klee/sql-tools/{README.md,dist-wasm/**,web/**}`；`klee/qr-tools/{README.md,dist-wasm/**,web/**}`。
  - 修改：`klee/Cargo.toml`（workspace.dependencies 扩展）；`rust-workspace/.agents/memory/known-issues.md`（新增 vite-plugin-wasm Node 限制、sqlformat lines_between_queries 两条坑）；`rust-workspace/.agents/memory/worklog.md`（本记录）。
  - 删除：无。重命名或移动：无。
- 重要方法与符号变更：
  - `sql-tools-core`：`SqlDialect::{Generic,Ansi,MySql,PostgreSQL,SQLite}`、`parse`、`validate_sql`、`format_sql`、`SqlToolsError`。
  - `qr-tools-core`：`generate_svg`、`generate_png`、`generate_png_base64`、`decode_image`、`parse_ec_level`、`QrToolsError`。
  - wasm 层统一 snake_case 函数 + `#[wasm_bindgen(js_name = ...)]` 导出驼峰名（clippy -D warnings 要求）。
- 验证结果：
  - `cargo test --workspace`：全部通过（新增 sql-tools-core 5、qr-tools-core 6；既有 textkit/json-to-toml 等不受影响）。
  - `cargo fmt --all`、`cargo clippy --workspace --all-targets -- -D warnings`：通过。
  - `wasm-pack build` 四个产物（两 crate × web/bundler）成功；SQL wasm 1.67 MB，QR wasm 646 KB。
  - `sql-tools/web` 与 `qr-tools/web`：`pnpm test`（6 + 7 通过，含真实 wasm 集成测试；QR 完成 PNG 生成→base64→解码还原端到端）；`pnpm run build`（vue-tsc + vite）通过。
  - 未做浏览器人工点测（vitest 集成测试已覆盖 wasm 真实执行路径；dev 入口 localhost:5175/5176）。
- 遗留问题：
  - sqlformat 0.5 `lines_between_queries` 未产生空行，未深究原因（详见 known-issues）。
  - QR 识别按灰度处理，非常规配色可能失败；未在真实浏览器中人工点测。

## 2026-11-30 klee 三个 WASM 工具整合为 web-tools（重命名 + 合并 web）

- 任务目标：按用户要求把 json-to-toml、sql-tools、qr-tools 整合为一个项目，统一命名，三个 web 演示合并为单页应用。
- 完成内容：
  - 7 个 crate 统一改名为 `web-tools-*` 前缀：`json-to-toml-core/wasm/cli` → `web-tools-json-core/wasm/cli`（CLI bin 名保留 `json2toml`）、`sql-tools-core/wasm` → `web-tools-sql-core/wasm`、`qr-tools-core/wasm` → `web-tools-qr-core/wasm`；同步更新 klee 根 `Cargo.toml` 的 workspace.dependencies、各 crate 依赖键与源码 `use` 引用。
  - wasm 产物重建到统一目录 `web-tools/dist-wasm/{json,sql,qr}/{web,bundler}`（文件名随 crate 名变为 `web_tools_*_wasm.js`）。
  - 三个独立 web 演示合并为 `web-tools/web` 单应用：`App.vue` 标签页容器 + `src/components/{JsonTomlTool,SqlTool,QrTool}.vue` + `src/adapters/{json,sql,qr}.ts`（端口 5174）。
  - 编写统一 `web-tools/README.md`（API、构建命令、前端结构、已知行为）；`examples/sample.json` 迁移至 `web-tools/examples/`。
  - 删除旧目录 `json-to-toml/`、`sql-tools/`、`qr-tools/`（内容已全部迁移或重建，均为本次/上次会话产物且除 sample.json 外未被 git 跟踪）。
- 文件变更：
  - 重命名或移动：`crates/json-to-toml-core` → `crates/web-tools-json-core`；`crates/json-to-toml-wasm` → `crates/web-tools-json-wasm`；`crates/json-to-toml-cli` → `crates/web-tools-json-cli`；`crates/sql-tools-core` → `crates/web-tools-sql-core`；`crates/sql-tools-wasm` → `crates/web-tools-sql-wasm`；`crates/qr-tools-core` → `crates/web-tools-qr-core`；`crates/qr-tools-wasm` → `crates/web-tools-qr-wasm`；`json-to-toml/examples/sample.json` → `web-tools/examples/sample.json`（原因：统一 web-tools 命名与目录）。
  - 新增：`web-tools/README.md`、`web-tools/web/**`（统一前端应用）、`web-tools/dist-wasm/**`（6 个新产物）。
  - 修改：`klee/Cargo.toml`（workspace.dependencies 三条路径依赖改名）；7 个 crate 的 `Cargo.toml`（package name、依赖键）；`web-tools-json-core/src/lib.rs` doc-test、`tests/conversion.rs`、`web-tools-json-{wasm,cli}/src/lib.rs|main.rs`、`web-tools-sql-wasm/src/lib.rs`、`web-tools-qr-wasm/src/lib.rs`（crate 引用改为新 lib 名）。
  - 删除：`json-to-toml/{README.md,dist-wasm/,web/}`、`sql-tools/`、`qr-tools/`（内容迁移后移除旧目录）。
- 重要方法与符号变更：crate 包名与 lib 名变更（`json_to_toml_core` → `web_tools_json_core`、`sql_tools_core` → `web_tools_sql_core`、`qr_tools_core` → `web_tools_qr_core`），所有 `use` 与 doc-test 引用同步；CLI bin 名 `json2toml` 保持不变；wasm 导出名（js_name）不变；wasm 产物文件名变为 `web_tools_*_wasm.js`。
- 验证结果：
  - `cargo fmt --all`、`cargo clippy --workspace --all-targets -- -D warnings`：通过。
  - `cargo test --workspace`：全部通过（含重命名后的 doc-test 与 cli 集成测试 10 条）。
  - `cargo build -p web-tools-json-cli --release`：通过。
  - `wasm-pack build` 6 个产物到 `web-tools/dist-wasm/{json,sql,qr}/{web,bundler}`：成功。
  - `web-tools/web`：`pnpm test` 13 通过（3 个 mock adapter + 1 个真实 wasm 集成测试，三个模块全部经 data URL 初始化执行）；`pnpm run build`（vue-tsc + vite）通过。
  - 发现并修复两个问题：`src/adapters/` 子目录化后相对 wasm 路径需三层（`../../../dist-wasm/`），mock 测试未暴露、vue-tsc 暴露；集成测试中 crate 自定义 `init()` 只是 panic hook，wasm 加载须用 wasm-bindgen default 导出 `__wbg_init`。已在 README 已知行为中记录。
- 遗留问题：
  - `json-to-toml/examples/sample.json` 原为 git 已跟踪文件，目录删除后 git status 将显示该文件删除（新位置 `web-tools/examples/sample.json` 未跟踪），下次提交时以新路径纳入版本控制。
  - 未做浏览器人工点测（wasm 真实执行路径已由集成测试覆盖；dev 入口 localhost:5174）。

## 2026-11-30 web-tools 浏览器实测（browser use）

- 任务目标：启动 `web-tools/web` dev 服务器并用内置浏览器人工验证三个工具。
- 完成内容：`pnpm dev` 启动（http://localhost:5174，Vite 8.4.0）；逐个标签页实测。
- 验证结果（全部在浏览器真实执行）：
  - JSON → TOML：点击"转换"，输出正确 TOML（`"name" = "web-tools"`、`["nested"]` 表结构），WASM 就绪提示正常。
  - SQL：格式化输出 `SELECT a, b FROM t WHERE x = 1` 排版正确；语法错误 `selec * from t` 显示 `Expected: an SQL statement, found: selec at Line: 1, Column: 1`。
  - 二维码：点击"生成"，SVG 与 PNG 同时渲染成功（截图确认）；识别上传控件存在，但 IAB 不支持文件上传，识别路径未在浏览器实测（已由 Node 集成测试覆盖端到端）。
  - 页面截图确认布局正常（标签页导航、状态提示、预览区）。
- 遗留问题：二维码"识别"仅缺浏览器人工点测；dev 服务器保持在后台运行（任务 ID exec_caf0d246）。

## 2026-11-30 web-tools/web 前端改为 Element Plus + Tailwind 4 + SCSS

- 任务目标：按用户要求把统一前端从手写 CSS 组件改为 Element Plus + Tailwind CSS 4 + SCSS。
- 完成内容：
  - `package.json` 增加 `element-plus`、`tailwindcss`、`@tailwindcss/vite`、`sass`；`pnpm-workspace.yaml` 的 `allowBuilds` 放行 `@parcel/watcher`；`vite.config.ts` 增加 `tailwindcss()` 插件。
  - `main.ts` 全量注册 Element Plus，按序引入 element-plus CSS → `tailwind.css`（`@import "tailwindcss"` 独立入口）→ `style.scss`；删除 `style.css`。
  - `App.vue` 改为 `el-tabs` 标签页；三个工具组件改用 `el-card`/`el-input`/`el-select`/`el-checkbox`/`el-input-number`/`el-image`/`el-upload`（QR 识别 `auto-upload=false` + `on-change`）/`el-tag`/`el-alert`/`ElMessage` 通知；布局用 Tailwind 工具类。
  - `style.scss` 增加 `body` 浅色背景与文字色，修复深色系统主题下页面外围发黑与浅色卡片不一致。
  - README 前端结构章节同步技术栈与 chunk 体积提示。
- 文件变更：
  - 新增：`web-tools/web/src/tailwind.css`、`web-tools/web/src/style.scss`。
  - 修改：`web-tools/web/{package.json,pnpm-workspace.yaml,vite.config.ts,src/main.ts,src/App.vue,src/components/JsonTomlTool.vue,src/components/SqlTool.vue,src/components/QrTool.vue,README.md 见上}`。
  - 删除：`web-tools/web/src/style.css`。
  - 重命名或移动：无。
- 重要方法与符号变更：三个组件模板整体改写为 Element Plus 组件树，反馈由页面内文本改为 `ElMessage.success/error`；QR 识别由原生 `<input type="file">` 改为 `el-upload` 的 `on-change(UploadFile)`；脚本逻辑（adapter 调用）不变。
- 验证结果：
  - `pnpm install`、`pnpm test`（13 通过，含真实 wasm 集成测试）、`pnpm run build`（vue-tsc + vite）：全部通过。
  - 浏览器实测（重启 dev server 后）：三个标签页全部复验——JSON 转换输出正确；SQL 格式化正确、语法错误经 `ElMessage` 显示行列信息；二维码生成 SVG/PNG 渲染正常；截图确认浅色主题布局正常。
  - 坑：`@import "tailwindcss"` 在旧 dev server 进程（配置变更未生效的缓存）下报 postcss ENOENT，重启 dev server 解决；Element Plus 按钮对两个汉字自动插空格（"转 换"），浏览器自动化定位需用正则 `/^转\s*换$/`。
- 遗留问题：Element Plus 全量注册导致主 JS chunk 约 1 MB（gzip 320 KB），有构建警告；后续可按需引入优化。

## 2026-11-30 web-tools 生产打包与预览验证

- 任务目标：执行生产构建并在浏览器中验证打包产物。
- 完成内容：`pnpm run build`（vue-tsc + vite，947ms）；`pnpm preview` 启动 dist 预览（http://localhost:4173）；内置浏览器逐项验证生产包。
- 验证结果（http://localhost:4173，真实生产产物）：
  - 三个 wasm 资源全部按需加载成功（传输大小：json 93 KB、sql 586 KB、qr 310 KB gzip）。
  - JSON → TOML 转换输出正确；SQL 格式化正确、语法错误经 ElMessage 显示行列位置；二维码 SVG/PNG 渲染正常（截图确认）。
  - `el-tabs` 默认渲染全部 pane（DOM 中三个组件同时存在），隐藏 pane 内容不参与交互，无功能影响。
- 产物清单：`dist/assets/` 主 JS 1002 kB（gzip 322 kB，Element Plus 全量注册）、CSS 370 kB（gzip 50 kB）、三个 wasm JS glue 约 3 kB + 各自 .wasm。
- 遗留问题：
  - 主 JS chunk 超 500 kB 构建警告（Element Plus 全量注册），后续可按需引入优化。
  - 内置浏览器自动化对 Element Plus 隐藏 pane 中重复按钮的 click 等待超时（force 亦超时），改用页面内 evaluate 触发 click 完成；功能本身正常，属自动化工具与 el-tabs 全量渲染的交互问题。
  - preview 服务器保持在后台运行（任务 ID exec_0df5dbc1），dev 服务器（exec_1aa11e2d）亦在运行。

## 2026-11-30 web-tools/web 按 vue3-project-init skill 规范重构

- 任务目标：按用户要求，用 `vue3-project-init` skill 的工程方式重构 web 前端（依赖、目录、布局、编码规范）。
- 完成内容：
  - 依赖补齐 skill 清单：`@vueuse/core`、`axios`、`vue-router`、`unplugin-auto-import`、`unplugin-vue-components`、`vite-plugin-vue-devtools`；Element Plus 改为按需自动导入（`ElementPlusResolver`），移除全量注册与全量 CSS。
  - `vite.config.ts` 按 skill 最小配置重写（vue/vueDevTools/tailwindcss/wasm/AutoImport/Components + `@` 别名），保留 vitest test 配置。
  - 目录重组：`src/router/index.ts`（hash 模式，/ /json /sql /qr）、`src/views/{JsonTomlTool,SqlTool,QrTool}.vue`、`src/components/AppSidebar.vue`、`src/assets/{main.css,main.scss}`、`src/api/{base.ts,types.ts}`（httpService + rawRequest + BaseResponse<T>，本项目无后端，按规范预置）。
  - 布局改为 skill 要求的左侧 `AppSidebar`（el-menu，`:default-active="route.path"` 路由驱动，router 模式）+ 右侧 `<router-view/>`（flex h-screen）。
  - 三个视图状态收拢为单个 `reactive` + `toRefs`，剪贴板改用 VueUse `useClipboard`，补 Loading（v-loading）/ Error（ElMessage + el-alert）/ Empty（el-empty）状态。
  - tsconfig 增加 `paths` 别名与自动生成的 `auto-imports.d.ts` / `components.d.ts`；README 前端结构章节重写。
- 文件变更：
  - 新增：`src/api/{base.ts,types.ts}`、`src/router/index.ts`、`src/components/AppSidebar.vue`、`src/views/{JsonTomlTool,SqlTool,QrTool}.vue`、`src/assets/{main.css,main.scss}`。
  - 删除：`src/components/{JsonTomlTool,SqlTool,QrTool}.vue`（移至 views）、`src/tailwind.css`、`src/style.css`。
  - 修改：`package.json`、`vite.config.ts`、`tsconfig.json`、`src/main.ts`、`src/App.vue`、`README.md`。
  - 重命名或移动：三个工具组件 `src/components/*.vue` → `src/views/*.vue`。
- 重要方法与符号变更：组件内状态由多个独立 `ref` 改为 `reactive` state + `toRefs`（`wasmReady/initError/input/output/...`）；复制逻辑改用 `useClipboard().copy`；视图间导航由 el-tabs 改为 vue-router（`/json` `/sql` `/qr`）；Element Plus 组件不再手动 import（自动导入，ElMessage 由 AutoImport 注入含样式）。
- 验证结果：
  - `pnpm install`、`pnpm test`（13 通过）、`npx vite build`（生成自动导入 dts）后 `pnpm run build`：全部通过；主 JS 由 1002 kB（gzip 322 kB）降至约 43 kB（gzip 16 kB），视图按路由分包。
  - 浏览器实测（重启 dev server）：侧栏菜单布局与路由驱动高亮正常；`/#/sql` 格式化输出正确；`/#/qr` 生成 SVG/PNG 正常、el-empty 空状态生效；截图确认。
  - 坑：`auto-imports.d.ts` 需先跑一次 vite build/dev 生成，否则 vue-tsc 报 `Cannot find name 'ElMessage'`；IAB 自动化对 el-menu-item 的合成 click 不触发路由、对部分按钮 locator click 超时（ElMessage 浮层遮挡嫌疑），菜单/按钮交互改用 role locator 直点或页面内 evaluate click。
- 遗留问题：`src/api/` 目前无业务调用（无后端）；axios 封装为规范预置，接入服务端时按 base-response/axios-wrapper 规范扩展。
