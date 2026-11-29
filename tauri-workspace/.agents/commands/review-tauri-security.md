# 审查 Tauri 安全配置

## 适用场景

- 发布前检查权限范围。
- 新增 fs/shell/http/sql 插件后复查。
- 引入远程内容、深链接或文件关联。
- 怀疑存在 XSS → 本地能力放大的风险。

## 执行步骤

1. 阅读 `.agents/skills/tauri-security/SKILL.md` 与 `references/capabilities-and-csp.md`。
2. 检查 `src-tauri/capabilities/*.json`：

   - 每个 capability 的 `windows` 是否必要。
   - 是否使用了 `fs:default`、`shell:default`、`http:default` 等宽泛权限。
   - scope 是否限定到具体路径、域名、命令。
   - 是否有 `remote.urls`，远程内容是否获得了不该有的能力。

3. 检查 `tauri.conf.json`：

   - `app.security.csp` 是否设置。
   - 是否包含 `'unsafe-eval'`，原因是什么。
   - `assetProtocol` 的 scope 是否最小。
   - `withGlobalTauri` 是否确实需要。
   - `dangerousDisableAssetCspModification` 是否被开启。

4. 检查前端：

   - 是否用 `innerHTML` 渲染用户/远程内容。
   - Markdown 是否转义或清洗。
   - 密钥是否出现在 `VITE_*` 或前端源码中。

5. 检查 Rust：

   - 命令是否把用户输入直接拼进路径/命令/SQL。
   - 是否有路径穿越、zip slip、任意 URL 请求风险。
   - 日志是否包含敏感信息。

6. 检查插件初始化与权限是否与代码实际使用一致。

## 完成标准

- 每条权限都能对应到具体功能。
- 不存在"任意文件/任意命令/任意 URL"的组合。
- 生产 CSP 合理，远程内容隔离。
- 发现的问题给出具体文件、行号与修复建议。

## 输出

按严重程度列出：问题、位置、影响、修复建议。不要泛泛而谈"注意安全"。
