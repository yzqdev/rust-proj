# QuickNote 已知坑

## 2026-12-11 Tauri CLI 插件版本校验

- 现象：`pnpm tauri build` 报 `Found version mismatched Tauri packages: tauri-plugin-fs (v2.8.0) : @tauri-apps/plugin-fs (v2.7.0)`。
- 原因：Rust `tauri-plugin-fs = "2"` 解析到 2.8.0，而 JS 侧手动指定了 2.7.0；Tauri CLI 要求同 major/minor。
- 解决：用 `cargo tree --depth 1` 查 Rust 实际版本，`pnpm add @tauri-apps/plugin-<name>@<相同版本>` 对齐。
- 规避：新增插件后先核对 `cargo tree` 与 `pnpm list --depth 0` 的版本再构建。

## 2026-12-11 windows 0.61 Win32 API 类型

- 现象：`RegisterHotKey` / `UnregisterHotKey` / `GetMessageW` 报 HWND 应为 `Option<HWND>`，mods 应为 `HOT_KEY_MODIFIERS`。
- 原因：windows 0.61 使用 newtype 包装（HOT_KEY_MODIFIERS(u32)）且 HWND 参数改 Option。
- 解决：`RegisterHotKey(None, id, HOT_KEY_MODIFIERS(m), vk)`；`GetMessageW(&mut msg, None, 0, 0)` 返回 `BOOL`，用 `.as_bool()` 判断；`RegSetValueExW` 的 value 参数是 `&[u8]`，宽字符串需 `std::slice::from_raw_parts(ptr as *const u8, len * 2)`。

## 2026-12-11 rusqlite 0.32 execute_batch 执行 PRAGMA journal_mode=WAL 报错

- 现象：Tauri setup panic `Failed to setup app: ... Execute returned results - did you mean to call query?`。
- 原因：`conn.execute_batch("PRAGMA journal_mode=WAL;")` 在 rusqlite 0.32 下对返回行的 PRAGMA 报此错。
- 解决：`let _: String = conn.query_row("PRAGMA journal_mode=WAL", [], |r| r.get(0))?;`。

## 2026-12-11 数据目录必须与旧 WPF 应用隔离

- 现象：若 Tauri 沿用 `%APPDATA%\QuickNote\quicknote.db`，启动读 settings 失败 `missing field hotkeyMods`（旧 WPF 的 settings JSON 枚举字段不同）。
- 原因：用户选择「全新数据结构」，不应复用旧应用数据文件。
- 解决：Tauri 数据目录改为 `%APPDATA%\QuickNote-Tauri\`，与旧 WPF 完全隔离；`load_settings` 对损坏 JSON 回退默认值。

## 2026-12-11 自定义线程消息用 WM_QUIT(0x0012) 导致应用启动即退出

- 现象：release 与 debug 二进制启动后立即退出（exit code 0，无 panic 日志）；`pnpm tauri dev` 也退出。
- 原因：热键监听线程的停止消息常量设为 `WM_QUIT_THREAD: u32 = 0x0012`，与系统 `WM_QUIT` 同值；`PostThreadMessageW` 发出后 Tauri 事件循环收到 `WM_QUIT` 而正常退出。
- 解决：改为 `WM_APP + 2 = 0x8002`，避免与系统消息冲突。修复后应用稳定启动。

## 2026-12-11 rusqlite 0.32 PRAGMA journal_mode 用 execute_batch 报错

- 现象：Tauri setup panic `Failed to setup app: ... Execute returned results - did you mean to call query?`。
- 原因：`conn.execute_batch("PRAGMA journal_mode=WAL;")` 对返回结果行的 PRAGMA 报此错。
- 解决：`let _: String = conn.query_row("PRAGMA journal_mode=WAL", [], |r| r.get(0))?;`。
