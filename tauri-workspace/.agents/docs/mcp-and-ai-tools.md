# MCP 与 AI 辅助开发工具

本文件整理 Tauri 开发中可以使用的 MCP（Model Context Protocol）服务与 AI 辅助工具。MCP 生态变化快，**以实际可访问的官方仓库与客户端配置为准**；本文只列有明确来源的服务，不虚构不存在的 MCP。

## 一、MCP 与普通 CLI 的区别

| 类型 | 工作方式 | 适用 |
|---|---|---|
| CLI 工具 | 在终端执行命令，读取输出 | 构建、测试、格式化、Git 操作 |
| MCP 服务 | 通过协议把工具暴露给 AI 客户端，AI 可直接调用 | 浏览器调试、数据库查询、文件检索、文档检索 |

MCP 不是"更高级的 CLI"：它让 AI 在对话中直接调用结构化工具，减少手工复制粘贴，但也扩大了权限面，需要限制作用域。

## 二、与 Tauri 开发相关的 MCP

| MCP | 发布方 | 主要用途 | 适用场景 | 注意事项 |
|---|---|---|---|---|
| Filesystem MCP | Model Context Protocol 官方参考实现 | 读写指定目录文件 | 让 AI 浏览项目、读取日志 | 只授权项目目录，不要授权整个用户目录 |
| Git MCP | 官方参考实现 | 查看状态、日志、diff、提交 | 代码审查、变更分析 | 禁止自动 push/reset；遵守 `.agents/docs/git_guide.md` |
| GitHub MCP Server | GitHub 官方 | 仓库、Issue、PR、Actions | 查看 CI、PR 评审、发布 | 使用最小权限 token；不要提交到仓库 |
| SQLite MCP | 官方参考实现 | 查询/检查 SQLite | 调试本地数据库、验证迁移 | 优先连接数据库副本，避免写用户数据 |
| Fetch MCP | 官方参考实现 | 抓取网页并转 Markdown | 查阅 Tauri/插件文档 | 只抓公开页面；注意内容可信度 |
| Chrome DevTools MCP | Google Chrome 团队 | 浏览器性能、网络、控制台、截图 | 调试前端页面与 WebView 远程调试 | 需要 Chromium 系浏览器；不要在生产环境开放调试端口 |
| Playwright MCP | Microsoft | 浏览器自动化与页面检查 | 端到端验证、复现 UI 问题 | 不作为默认测试方案；桌面应用优先 Rust/组件测试 |
| Context7 MCP | Upstash（第三方） | 检索库/框架文档 | 查最新 API 用法 | 第三方服务，版本与覆盖范围需自行验证 |

说明：

- 截至 2026-11-27，未确认 Tauri 官方提供 MCP server；社区若有 `tauri-mcp` 类项目，需检查发布者、仓库活跃度与权限范围，不要默认可信。
- 未确认存在官方 `rust-analyzer` MCP；Rust 代码分析优先用编辑器语言服务、`cargo clippy`、`cargo check`。
- 上表中的"官方参考实现"指 `modelcontextprotocol/servers` 仓库中的示例服务；具体包名与启动方式以仓库 README 为准。

## 三、配置方式

不同客户端（Trae、Claude Desktop、VS Code 等）的配置文件位置与格式不同，按其文档放置。通用结构大致为：

```json
{
  "mcpServers": {
    "filesystem": {
      "command": "npx",
      "args": ["-y", "@modelcontextprotocol/server-filesystem", "F:\\rust-proj\\tauri-workspace"]
    },
    "sqlite": {
      "command": "uvx",
      "args": ["mcp-server-sqlite", "--db-path", "F:\\path\\to\\app.db"]
    }
  }
}
```

要点：

- 包名、命令（`npx` / `uvx` / 可执行文件）以对应仓库为准；不要照抄未经验证的名称。
- Windows 路径使用双反斜杠或正斜杠。
- 需要 token 的服务用环境变量注入，不写进仓库。
- 配置后先在客户端确认工具可见，再让 AI 调用。

## 四、安全边界

| 风险 | 措施 |
|---|---|
| 文件 MCP 权限过大 | 只授权项目目录；不授权 `C:\Users\<user>` 或整个磁盘 |
| Git MCP 误操作 | 禁止 push/reset/clean；提交前人工确认 diff |
| 数据库 MCP 写生产数据 | 连接副本或只读账号；写操作先备份 |
| GitHub token 泄露 | 最小 scope；使用短期 token；不写入文件 |
| 浏览器 MCP 访问敏感页面 | 只用测试账号；不登录生产后台 |
| 文档 MCP 返回过时内容 | 与官方文档交叉验证，记录版本 |

MCP 工具的调用同样受 `AGENTS.md` 的 Git 与危险操作规则约束；任何可能造成数据丢失的操作都要先说明并获得授权。

## 五、推荐的 AI 辅助工作流

### 1. 理解现有项目

```text
Filesystem MCP 浏览目录 → 读取 Cargo.toml / package.json / tauri.conf.json
→ 读取 .agents/skills/INDEX.md 选择 Skill
→ 读取相关 SKILL.md 与 docs
```

### 2. 排查前端问题

```text
Chrome DevTools MCP / WebView2 远程调试
→ 看 Console、Network、Performance
→ 定位是前端、IPC 还是 Rust
```

### 3. 排查数据问题

```text
SQLite MCP 连接数据库副本
→ 查看表结构、索引、查询计划
→ 验证迁移后的数据
```

### 4. 查阅文档

```text
Fetch MCP 抓取 v2.tauri.app 对应页面
→ 记录适用版本
→ 与 docs/references-official.md 交叉核对
```

### 5. 代码审查

```text
Git MCP 读取 diff
→ 对照 tauri-security / tauri-architecture Skill
→ 输出问题、位置、修复建议
```

## 六、不推荐的做法

- 让 MCP 自动执行 `git push`、`git reset`、批量删除。
- 给文件 MCP 整个磁盘的读写权限。
- 用浏览器 MCP 登录真实生产账号做自动化。
- 把 MCP 返回的文档内容当作唯一事实，不核对版本。
- 为了"工具数量"安装大量不用的 MCP；每个服务都是额外的权限与维护成本。
