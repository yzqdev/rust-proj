# 创建 Tauri 2 应用

## 适用场景

- 从零创建桌面应用。
- 把现有 Vue/React 前端接入 Tauri。
- 需要选择前端框架、包管理器与项目结构。

## 执行步骤

1. 阅读 `.agents/skills/tauri-project/SKILL.md`，确认是新建还是接入现有项目。
2. 查看 `.agents/docs/environment.md`，确认 Node、pnpm、Rust、MSVC、WebView2 可用。
3. 新建项目：

   ```powershell
   pnpm create tauri-app
   ```

4. 接入现有项目：

   ```powershell
   pnpm add -D @tauri-apps/cli@latest
   pnpm tauri init
   ```

5. 按 `.agents/docs/command-cheatsheet.md` 核对 `devUrl`、`frontendDist`、`beforeDevCommand`、`beforeBuildCommand`。
6. 参考 `.agents/skills/tauri-architecture/SKILL.md` 规划目录：`commands/`、`services/`、`repositories/`、`models/`。
7. 按 `.agents/skills/tauri-frontend/SKILL.md` 配置 Vite、TypeScript、Tailwind CSS 4 或 Element Plus（如需要）。
8. 运行验证：

   ```powershell
   pnpm install
   pnpm tauri dev
   ```

## 完成标准

- `pnpm tauri dev` 能打开窗口并显示前端页面。
- `cargo check` 通过。
- `tauri.conf.json` 的 `devUrl` 与 Vite 端口一致。
- `capabilities/default.json` 存在，包含 `core:default`。
- 若接入现有项目，原前端开发命令仍可单独运行。

## 输出

简要说明：项目类型、使用的框架、启动命令、目录结构、尚未配置的部分（图标、数据库、权限等）。
