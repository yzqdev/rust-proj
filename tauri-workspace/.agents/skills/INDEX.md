# Skills 索引

本工作区的 Skills 按开发场景组织，每个 Skill 是一个 `SKILL.md`，必要时带 `references/` 深入资料。先读 `SKILL.md` 建立整体认知，再按需进入 `references/`。

| Skill | 用途 | 典型触发 |
|---|---|---|
| [tauri-core](tauri-core/SKILL.md) | Tauri 2 架构、运行流程、生命周期、Tauri 1→2 差异 | "Tauri 怎么运行"、"wry/tao 是什么"、"这是 Tauri 1 还是 2 的写法" |
| [tauri-project](tauri-project/SKILL.md) | 项目创建、接入现有前端、`src-tauri` 结构、配置组织 | "新建 Tauri 项目"、"Vue 项目接入 Tauri"、改 `tauri.conf.json` |
| [tauri-command](tauri-command/SKILL.md) | Rust 命令、参数/返回值、错误类型、State、异步与后台任务 | 写 `#[tauri::command]`、共享状态、不要阻塞主线程 |
| [tauri-ipc](tauri-ipc/SKILL.md) | invoke、事件、Channel、窗口定向通信、Rust/TS 类型映射 | 设计前后端接口、长任务进度、事件收不到 |
| [tauri-plugin](tauri-plugin/SKILL.md) | 官方插件使用、权限配置、自定义插件与 ACL | "用 fs/dialog/sql 插件"、"开发自己的插件" |
| [tauri-security](tauri-security/SKILL.md) | ACL、Capabilities、Permissions、Scopes、CSP、远程内容 | 权限被拒、收紧文件/HTTP/Shell、CSP 配置 |
| [tauri-window](tauri-window/SKILL.md) | 多窗口、自定义标题栏、托盘、菜单、快捷键、单实例、深链接 | 多窗口、托盘常驻、开机启动、全局快捷键 |
| [tauri-frontend](tauri-frontend/SKILL.md) | TypeScript、Vue 3、React、Vite、pnpm、Tailwind 4、Element Plus | 搭建前端、Pinia/Zustand、暗色主题、桌面布局 |
| [tauri-database](tauri-database/SKILL.md) | SQLite、SQLx、rusqlite、SQL 插件、Store、Stronghold | 数据库初始化、迁移、Repository、保存配置 |
| [tauri-windows](tauri-windows/SKILL.md) | Windows API、注册表、文件关联、电源、DPI、UAC、安装包 | 调用 Win32、写注册表、Windows Hello、提权 |
| [tauri-cross-platform](tauri-cross-platform/SKILL.md) | macOS/Linux 适配、签名公证、WebKitGTK、AppImage/deb/rpm | 跨平台构建、macOS 公证、Linux 依赖 |
| [tauri-architecture](tauri-architecture/SKILL.md) | 分层、模块化、Repository/Service/DTO、依赖注入、大型项目 | 设计项目结构、重构臃肿 `lib.rs`、拆分业务域 |
| [tauri-debug](tauri-debug/SKILL.md) | 调试、日志、DevTools、权限排查、Rust/前端测试、打包后验证 | 白屏、命令失败、写测试、仅 Release 复现 |
| [tauri-performance](tauri-performance/SKILL.md) | 启动、编译与体积、前端资源、IPC、内存/CPU、数据库优化 | 启动慢、卡顿、包体大、IPC 慢 |
| [tauri-release](tauri-release/SKILL.md) | 打包、NSIS/MSI/DMG/AppImage、签名、公证、updater、CI | 生成安装包、代码签名、自动更新、GitHub Actions |

## 按任务找 Skill

| 我要做的事 | 先看 |
|---|---|
| 从零建一个 Tauri + Vue/React 项目 | `tauri-project` → `tauri-frontend` |
| 把现有前端变成桌面应用 | `tauri-project` |
| 写一个前端能调用的后端功能 | `tauri-command` → `tauri-ipc` |
| 做长任务进度条 | `tauri-ipc`（Channel 示例） |
| 用文件对话框读写文件 | `tauri-plugin` → `tauri-security` |
| 做多窗口/托盘/快捷键 | `tauri-window` |
| 保存设置与业务数据 | `tauri-database` |
| 调用 Windows 注册表/系统 API | `tauri-windows` |
| 打包并签名发布 | `tauri-release` |
| 实现自动更新 | `tauri-release` |
| 应用启动慢/内存高 | `tauri-performance` → `tauri-debug` |
| 权限报错/白屏/命令失败 | `tauri-debug` → `tauri-security` |
| 重构越来越乱的项目 | `tauri-architecture` |

## 与 docs 的分工

- `skills/` 回答"这类功能在这个项目里怎么理解和开发"。
- `../docs/` 保存事实与参考：版本基线、命令、配置字段、插件清单、crate 清单、排查索引。
- `../commands/` 是具体任务的入口指令。

同一事实只维护一个权威来源：版本看 `../docs/references-official.md`，命令看 `../docs/command-cheatsheet.md`，配置字段看 `../docs/config-reference.md`，插件看 `../docs/plugins-catalog.md`，问题排查看 `../docs/troubleshooting.md`。
