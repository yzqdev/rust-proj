# gacha-tool 项目踩坑记录（known-issues.md）

> 只记本项目特有的坑；Tauri/Rust/工作区通用坑写根 `.agents/memory/known-issues.md`。
> 更新规则：确认原因或解决方式后追加/修订，查重不重复。

## 项目特有坑

### 2026-11-28 tauri.conf.json app.windows 与 setup 内 WebviewWindowBuilder 重复建窗（本项目实例）

- 现象：panic `a webview with label main already exists`。
- 原因：本项目需要"隐藏创建→恢复窗口状态→显示"流程，但配置里又声明了窗口。
- 解决方式：`app.windows` 置空数组，窗口全部在 setup 中创建（通用机制见根 known-issues.md）。

### 2026-12-01 设置页开关点了弹回：flag() 只认 '1'，toggle() 写入 'true'/'false'

- 现象：通用设置里的开关点击后视觉无变化/弹回，配置值实际写成 `true`/`false` 字符串。
- 原因：`SettingsView.vue` 的 `toggle()` 用 `String(value)` 写入，el-switch 的 `@change` 参数是 boolean；`flag()` 判定 `=== '1'`，两者口径不一致。
- 解决方式：`toggle()` 内先把 boolean 归一化为 `'1'/'0'` 再写配置；开机启动 IPC 参数也按归一化后的字符串判断。
