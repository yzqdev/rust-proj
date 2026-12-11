# QuickNote (Tauri 2)

由 WPF 项目 `F:\vsProj\CsharpProj\MyApp\WinTools\QuickNote` 迁移而来的便签桌面应用。

技术栈：Tauri 2 + Vue 3 + TypeScript + Vite 8 + Rust + SQLite（rusqlite）。

## 开发

```powershell
cd F:\rust-proj\tauri-app\QuickNote
pnpm install
pnpm tauri dev
```

## 构建

```powershell
pnpm tauri build
```

产物：`src-tauri/target/release/bundle/`（MSI + NSIS）。

## 数据

- 数据目录：`%APPDATA%\QuickNote-Tauri\`（与 WPF 原版完全隔离）
- 表：`pages` / `recycle` / `settings`
- 不读取旧 WPF 数据（用户选择全新数据结构）

## 功能

- 多页签便签：新建、重命名、锁定/解锁、★置顶标记、拖拽排序、左右移动、关闭（回收站/直接删除）
- 编辑器：行号、自动换行、缩进/反缩进、列表续行、删词、计算表达式（Ctrl+Enter）、插入提醒（Ctrl+E）、便捷复制
- 查找/替换（Ctrl+F/Ctrl+H）、全局搜索（Ctrl+Shift+F）、跳转到行
- 工具：文本处理（Base64/URL/HEX/MD5/SHA1/SHA256）、回收站、提醒列表、字体、透明度、设置
- 系统：全局热键（默认 Alt+Z，冲突自动回退 Alt+Shift+Z）、系统托盘、鼠标角触发、剪贴板收集、开机自启动（Windows 注册表）

## 快捷键

| 快捷键 | 功能 |
|---|---|
| Alt+Z | 显示/隐藏窗口（全局） |
| Esc | 隐藏窗口 |
| F10 | 切换标签栏位置（上/左） |
| Alt+D | 页面列表 |
| Ctrl+Shift+F | 全局搜索 |
| Ctrl+F / Ctrl+H | 查找/替换 |
| Ctrl+Enter | 计算选中表达式/当前行 |
| Ctrl+E | 插入提醒 |
| Ctrl+0..9 | 切换对应页签 |
| 自定义 | 页签右键设置快捷键 |

## 架构

```
src/                     Vue 3 前端
  App.vue                主界面（菜单/页签/编辑器/状态栏/对话框联动）
  api.ts                 Tauri invoke 封装
  types.ts               共享类型
  components/            对话框组件
src-tauri/
  src/lib.rs             Builder、托盘、定时器、事件
  src/commands.rs        Tauri 命令
  src/db.rs              SQLite 持久化
  src/models.rs          DTO
  src/expr.rs            表达式求值器
  src/textproc.rs        文本处理
  src/search.rs          搜索与提醒解析
  src/system.rs          Windows 系统能力
```
