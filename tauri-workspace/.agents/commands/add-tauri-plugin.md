# 添加或配置 Tauri 插件

## 适用场景

- 需要文件、对话框、通知、数据库、更新等能力。
- 插件已安装但前端调用失败。
- 需要收紧插件权限或配置作用域。

## 执行步骤

1. 阅读 `.agents/docs/plugins-catalog.md`，确认插件确实存在且适合当前需求。
2. 阅读 `.agents/skills/tauri-plugin/SKILL.md`，检查使用条件。
3. 安装：

   ```powershell
   pnpm tauri add <plugin-name>
   ```

   或在 `src-tauri` 与项目根分别安装 Cargo/npm 依赖。
4. 检查四件事：

   - `src-tauri/Cargo.toml` 有插件 crate。
   - `package.json` 有 `@tauri-apps/plugin-*`。
   - `src-tauri/src/lib.rs` 已调用 `plugin(...)`。
   - `src-tauri/capabilities/*.json` 已声明权限。

5. 按 `.agents/skills/tauri-security/SKILL.md` 收紧权限：

   - 用单命令权限替代 `xxx:default`。
   - 为 fs/http/shell 配置最小 scope。
   - 确认 `windows` 覆盖实际窗口 label。

6. 在 `src-tauri/gen/schemas/desktop-schema.json` 中核对权限标识符，不要猜。
7. 重新构建并验证前端调用。

## 完成标准

- 前端 API 调用成功，无 "not allowed"。
- 权限文件能解释每条权限的用途。
- 未引入不必要的全量 scope。
- 插件配置字段来自官方文档或 schema，而不是猜测。

## 输出

说明：新增插件、权限变更、配置字段、验证结果、仍需用户提供的凭据或系统配置。
