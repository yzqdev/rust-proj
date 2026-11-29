# Tauri 工作区长期知识（MEMORY.md）

> 工作区根级长期知识。项目级记忆在 `projects/<项目标识>/`（见下方多项目记忆节）。
> 更新规则：查重更新，不重复添加；对话中产生长期知识时即写入，不等交接（AGENTS.md 规则二）。

## 多项目记忆

- 项目路由表：[projects/INDEX.md](../../projects/INDEX.md)——新对话给出项目绝对路径时先查该表。
- 记忆根解析：能唯一匹配表中项目 → 项目级记忆写 `projects/<项目标识>/{current-task.md,MEMORY.md,known-issues.md}`；否则写本目录。
- 工作区级内容（环境、gen-skill 规则、AI 工作区自身）始终写本目录，不下沉项目目录。
- 初始化/维护多项目结构用 `/setup-projects`；分析产物仍放 `.ai-workspace/`，不写 `projects/`。

## 工作区级长期知识

### 数据共享约定

- 所有 Rust/Tauri 项目共享 `CARGO_TARGET_DIR=F:/deps/cargo-target`（用户级环境变量），构建产物不占各项目目录；不在项目内执行 `cargo clean`。
- 本机 Tauri CLI 未全局安装，一律用项目内 `pnpm tauri`（`@tauri-apps/cli` devDependency）。

### 工作流约定

- tauri-app/ 下项目的项目级记忆登记在 `projects/INDEX.md`；新增项目时按 INDEX「新项目接入」流程补登记。
- pnpm 12 会拦截依赖安装脚本：涉及 esbuild 等需构建脚本的依赖，在 `pnpm-workspace.yaml` 放行（`onlyBuiltDependencies` / `allowBuilds`）。
