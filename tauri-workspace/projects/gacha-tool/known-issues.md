# gacha-tool 项目踩坑记录（known-issues.md）

> 只记本项目特有的坑；Tauri/Rust/工作区通用坑写根 `.agents/memory/known-issues.md`。
> 更新规则：确认原因或解决方式后追加/修订，查重不重复。

## 项目特有坑

### 2026-11-28 tauri.conf.json app.windows 与 setup 内 WebviewWindowBuilder 重复建窗（本项目实例）

- 现象：panic `a webview with label main already exists`。
- 原因：本项目需要"隐藏创建→恢复窗口状态→显示"流程，但配置里又声明了窗口。
- 解决方式：`app.windows` 置空数组，窗口全部在 setup 中创建（通用机制见根 known-issues.md）。
