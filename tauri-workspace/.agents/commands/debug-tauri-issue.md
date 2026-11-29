# 排查 Tauri 问题

## 适用场景

- 开发模式白屏、打包后白屏。
- `invoke` 报命令不存在、参数错误、权限拒绝。
- 事件收不到、窗口 API 不可用。
- 仅在 Release、仅在某平台复现。

## 执行步骤

1. 阅读 `.agents/skills/tauri-debug/SKILL.md` 的排查流程。
2. 收集信息：

   ```powershell
   pnpm tauri info
   ```

   记录操作系统、WebView 版本、Tauri/CLI 版本。

3. 分层定位：

   - 前端：打开 WebView 开发者工具，看 Console/Network。
   - IPC：检查命令注册、参数命名、返回值序列化。
   - Rust：看终端完整日志的第一段错误。
   - 权限：检查 capability 与 `gen/schemas`。
   - 打包：用 `pnpm tauri build --debug` 对比。

4. 对照 `.agents/docs/troubleshooting.md` 的现象表，缩小原因。
5. 做最小复现：去掉无关插件、窗口、页面，保留能复现的代码。
6. 修复后验证原问题与相邻功能，确认没有引入回归。
7. 如果这是一个容易复发的坑，按 `AGENTS.md` 规则记录到 `.agents/memory/known-issues.md`。

## 完成标准

- 能说明问题发生在哪一层、根因是什么。
- 修复方案有验证结果。
- 没有通过删除用户代码、放宽全部权限来"解决"问题。
- 必要时补充了测试或日志。

## 输出

说明：现象、根因、修改文件、验证结果、遗留风险。不要只给结论而不说明证据。
