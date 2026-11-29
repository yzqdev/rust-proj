# Tauri 2 AI 开发工作区生成任务（prompt.md）

## 一、任务目标

我希望使用 `gen-skill` Skill，在当前 AI 工作区中生成一套完整、系统、尽可能详尽的 **Tauri 2 桌面应用开发 AI 工作区**。

这套工作区专门用于 Tauri 桌面应用的：

- 项目创建与初始化
- 日常开发与维护
- Rust 后端开发
- TypeScript 前端开发
- Vue / React 前端集成
- 前后端 IPC 通信
- Tauri 插件使用与开发
- Windows / macOS / Linux 系统集成
- 桌面应用架构设计
- 调试、测试与性能优化
- 应用构建、打包、签名与发布

目标不是简单收集几个 Tauri 示例，而是构建一套能够长期使用的专业 AI 开发知识库，使 AI 能够在面对不同 Tauri 项目时，快速理解架构、选择合适的技术方案、编写规范代码、排查问题并完成完整开发任务。

请使用 `gen-skill` Skill 完成工作区生成，不要仅仅给出工作区设计方案或生成一份简单的 Markdown 教程。

---

## 二、技术基线与版本要求

以以下技术体系作为工作区的主要技术基线：

| 技术 | 定位 |
|---|---|
| Tauri 2.x | 桌面应用框架 |
| Rust | 后端开发语言 |
| TypeScript | 前端主要开发语言 |
| JavaScript | 前端基础与兼容知识 |
| Vue 3 | 重点支持的前端框架 |
| React | 重点支持的前端框架 |
| Vite | 前端构建工具 |
| pnpm | 前端包管理工具 |
| Tailwind CSS 4 | 样式体系 |
| Element Plus | Vue UI 组件库 |
| Tokio | Rust 异步运行时 |
| Serde | 数据序列化与反序列化 |
| SQLx / rusqlite | SQLite 数据库访问 |
| Tracing | Rust 日志与诊断 |

版本要求：

1. 以当前稳定版本的 Tauri 2 为主，不能将 Tauri 1 的 API 当作 Tauri 2 使用。
2. Rust 相关内容以当前稳定 Rust 工具链为准。
3. Vue 以 Vue 3 为主，React 以当前稳定版本为准。
4. TypeScript、Vite、pnpm 等工具以当前稳定版本为准。
5. Tailwind CSS 重点使用 v4 的配置与使用方式，不要混用旧版配置。
6. Element Plus 重点支持 Vue 3。
7. 对可能发生变化的 API、配置项、插件版本和命令，标注适用版本。
8. 不要随意编造 API、命令、配置字段和插件功能。
9. 如果某个技术的最新版本与 Tauri 兼容性尚未确认，应明确标注，而不是直接推荐。
10. 优先查阅官方文档、官方仓库和官方示例。

---

## 三、与现有 Rust AI 工作区的知识复用

我已经拥有一套独立的 Rust AI 工作区，专门用于 Rust 程序开发,在F:\rust-proj\rust-workspace。

新建的 Tauri 工作区需要与现有 Rust 工作区形成互补关系，而不是重复建设。

请遵循以下原则：

1. Rust 基础语法、所有权、借用、生命周期、Trait、泛型、Cargo 等通用知识，优先复用现有 Rust 工作区。
2. 不要将整个 Rust 工作区的文档重新复制到 Tauri 工作区。
3. Tauri 工作区应重点讲解 Rust 在 Tauri 项目中的具体使用方式。
4. 对 Tauri 后端开发所必需的 Rust 知识，可以进行针对性补充。
5. 当 Tauri 开发涉及 Tokio、Serde、错误处理、异步编程等内容时，重点讲解它们在 Tauri 中的使用方式。
6. 如果需要引用 Rust 工作区，先识别现有工作区的实际位置和知识组织方式，不要擅自假定目录结构。
7. 如果两个工作区存在知识重复，以引用、索引或简要说明为主，不要维护两份完全相同的文档。
8. 如果现有 Rust 工作区的某些知识不足以支撑 Tauri 开发，可以补充 Tauri 专属说明，但不要修改原 Rust 工作区，除非确实有必要且经过评估。

两个工作区应该保持独立：

- Rust 工作区：负责 Rust 通用开发知识。
- Tauri 工作区：负责 Tauri 桌面应用开发知识。

---

# 四、核心知识体系

请尽可能完整地覆盖以下内容。

## 4.1 Tauri 2 基础知识

系统讲解 Tauri 2 的整体架构和核心原理。

需要包括：

- Tauri 是什么
- Tauri 的设计目标
- Tauri 与 Electron、Wails、Neutralino.js 的区别
- Tauri 2 的架构组成
- Rust Backend 与 Frontend 的关系
- WebView 工作机制
- Tauri Core 的职责
- Wry 的作用
- Tao 的作用
- WebView2、WKWebView、WebKitGTK
- Tauri 2 的运行流程
- 应用启动与退出生命周期
- Tauri 项目目录结构
- Tauri 配置文件
- tauri.conf.json
- capabilities 配置
- permissions 权限体系
- Tauri 1 与 Tauri 2 的主要区别
- Tauri 2 的插件体系
- Tauri 2 的安全模型
- 多窗口应用架构

每个知识点都需要配合必要的示例和实际使用场景。

## 4.2 Tauri CLI 与常用命令

详细整理 Tauri CLI 的安装、配置与使用。

包括：

- 安装 Rust
- 安装 Node.js
- 安装 pnpm
- 安装 Tauri CLI
- 创建 Tauri 项目
- 初始化 Tauri
- 添加 Tauri 到现有前端项目
- 开发模式启动
- 前端开发服务器
- Rust 后端编译
- Debug 构建
- Release 构建
- 构建指定平台
- 生成安装包
- 清理构建产物
- 插件添加与配置
- Tauri CLI 常见参数
- 环境变量
- 项目配置
- 开发服务器配置

重点整理以下命令的使用方式：

```powershell
cargo install tauri-cli
pnpm add -D @tauri-apps/cli
pnpm tauri init
pnpm tauri dev
pnpm tauri build
pnpm tauri info
pnpm tauri add
cargo check
cargo build
cargo build --release
cargo test
cargo clippy
cargo fmt
```

注意：

- 核实命令在当前 Tauri 2 版本中是否可用。
- 区分 Rust Cargo 命令和 Tauri CLI 命令。
- 说明命令执行目录。
- 说明命令的用途、参数和典型场景。
- 提供 PowerShell 7 环境下的使用示例。
- 说明 Windows 下的开发依赖和环境准备。

## 4.3 Tauri 项目初始化与配置

详细讲解：

- 使用官方脚手架创建项目
- 在现有 Vue 项目中集成 Tauri
- 在现有 React 项目中集成 Tauri
- 前端项目与 Rust 项目的关系
- Tauri 项目目录结构
- src-tauri 目录
- Cargo.toml
- tauri.conf.json
- build.rs
- capabilities
- permissions
- icons
- resources
- bundle
- identifier
- productName
- version
- frontendDist
- devUrl
- beforeDevCommand
- beforeBuildCommand
- app.windows
- app.security
- bundle.targets
- bundle.resources

针对重要配置字段，说明：

- 字段用途
- 类型
- 默认值（能够确认时）
- 配置示例
- 常见错误
- 对构建和运行的影响

## 4.4 Rust 后端开发

重点讲解 Tauri 环境下的 Rust 后端开发。

包括：

### Commands

- `#[tauri::command]`
- Command 参数
- Command 返回值
- 异步 Command
- 错误返回
- 自定义错误类型
- 参数序列化
- 前端 invoke 调用
- Command 注册
- `generate_handler!`
- Command 模块组织
- Command 与业务逻辑分离

### State 状态管理

- `tauri::State`
- `manage`
- 应用级状态
- 全局共享状态
- Mutex
- RwLock
- Arc
- 异步锁
- 多线程访问
- 状态生命周期
- 并发安全

### 其他后端知识

- Rust 异步编程
- Tokio
- 线程池
- 后台任务
- 消息通信
- Channel
- Event
- 应用生命周期
- 错误处理
- 日志记录
- 配置管理
- 数据持久化
- 进程管理
- 系统命令调用

重点说明如何避免阻塞主线程，以及如何合理处理长时间运行的任务。

## 4.5 前后端 IPC 通信

这是 Tauri 的核心内容，需要重点讲解。

包括：

- `invoke`
- `@tauri-apps/api/core`
- Commands
- Events
- `emit`
- `listen`
- `once`
- `Channel`
- `Channel<T>`
- `WebviewWindow`
- `Window`
- 前端向 Rust 发送请求
- Rust 向前端发送事件
- 前端监听后端任务进度
- 后端任务状态反馈
- 双向通信
- 数据序列化
- JSON 数据传输
- 错误传递
- IPC 性能优化

需要提供完整示例：

1. 前端调用 Rust Command。
2. Rust Command 接收复杂对象。
3. Rust 返回结构化数据。
4. Rust 主动通知前端。
5. 前端监听后端事件。
6. 长任务通过 Channel 反馈进度。
7. 前后端共享业务状态。
8. IPC 错误处理与类型定义。

需要特别讲解 TypeScript 类型与 Rust 数据结构之间的映射关系。

## 4.6 Tauri 2 插件体系

系统讲解官方插件和第三方插件。

需要覆盖：

### 官方插件

重点整理以下插件：

- tauri-plugin-fs
- tauri-plugin-dialog
- tauri-plugin-shell
- tauri-plugin-http
- tauri-plugin-notification
- tauri-plugin-clipboard-manager
- tauri-plugin-os
- tauri-plugin-process
- tauri-plugin-updater
- tauri-plugin-autostart
- tauri-plugin-store
- tauri-plugin-log
- tauri-plugin-global-shortcut
- tauri-plugin-window-state
- tauri-plugin-deep-link
- tauri-plugin-single-instance
- tauri-plugin-sql
- tauri-plugin-stronghold
- tauri-plugin-barcode-scanner（如适用）
- 其他官方维护或生态中常用的插件

对每个插件说明：

- 插件功能
- 适用场景
- 安装命令
- Rust 端初始化
- 前端 API 使用
- 权限配置
- 完整代码示例
- 注意事项
- 版本兼容性

对于已经废弃、停止维护或不再推荐的插件，需要明确标记。

不要因为插件名称相似就假设它属于官方插件。

## 4.7 Tauri 插件开发

除了使用插件，还需要掌握如何开发自己的 Tauri 插件。

包括：

- Tauri 插件架构
- 插件目录结构
- Rust 插件开发
- `tauri::plugin::Builder`
- 插件初始化
- 插件配置
- 插件状态管理
- 插件 Command
- 插件权限定义
- 插件 ACL
- 插件前端 API
- TypeScript 类型声明
- 插件注册
- 插件生命周期
- 插件错误处理
- 插件发布
- 本地插件引用
- 工作区内插件开发

提供一个完整的自定义插件示例，展示 Rust 插件和 TypeScript API 的配合方式。

## 4.8 Capabilities、Permissions 与安全机制

这是 Tauri 2 与 Tauri 1 的重要区别之一，需要深入讲解。

包括：

- ACL 权限模型
- Capabilities
- Permissions
- Scopes
- Plugin Permissions
- 自定义权限
- 默认权限
- 窗口权限绑定
- Webview 权限
- 权限组合
- 权限最小化原则
- 文件访问范围
- Shell 命令执行权限
- HTTP 请求权限
- CSP
- 前端安全
- XSS 风险
- 外部 URL
- 不可信内容隔离
- Rust 后端安全边界

需要提供常见权限配置案例，并说明权限配置错误时如何定位问题。

特别注意：不能为了方便直接开放所有权限，必须讲解最小权限原则。

## 4.9 窗口与桌面 UI

深入讲解桌面应用的窗口管理。

包括：

- 创建窗口
- 多窗口管理
- 窗口标题
- 窗口大小
- 最小尺寸
- 最大尺寸
- 窗口位置
- 居中
- 无边框窗口
- 透明窗口
- 始终置顶
- 全屏
- 最小化
- 最大化
- 关闭窗口
- 隐藏窗口
- 窗口焦点
- 窗口拖动
- 窗口阴影
- 自定义标题栏
- 窗口事件
- 窗口状态保存
- Webview 管理
- 多显示器适配

同时讲解：

- 系统托盘
- Tray Icon
- 系统菜单
- Menu
- Context Menu
- 系统通知
- 全局快捷键
- 单实例运行
- 开机启动
- 深度链接
- 文件关联

提供实际桌面应用中的常见实现方案。

## 4.10 前端技术体系

Tauri 工作区需要具备完整的前端开发知识。

### TypeScript / JavaScript

包括：

- JavaScript 基础
- TypeScript 基础
- 类型系统
- Interface
- Type
- Generic
- Promise
- Async / Await
- 模块化
- ES Modules
- Fetch
- JSON
- Web API
- DOM
- 事件机制
- 错误处理
- 前端调试

### Vue 3

重点支持：

- Composition API
- `<script setup>`
- ref / reactive
- computed
- watch / watchEffect
- 生命周期
- Props / Emits
- Provide / Inject
- Composables
- Pinia
- Vue Router
- VueUse
- 组件封装
- 组件通信
- 状态管理
- 性能优化

### React

重点支持：

- Function Component
- Hooks
- useState
- useEffect
- useMemo
- useCallback
- Context
- Zustand
- React Router
- 组件设计
- 状态管理
- 性能优化

### 前端构建工具

包括：

- Vite
- pnpm
- npm
- package.json
- pnpm-workspace
- TypeScript 配置
- ESLint
- Prettier
- 构建优化
- 环境变量
- 资源路径
- 开发服务器
- 生产构建

### UI 与 CSS

重点包括：

- Tailwind CSS 4
- Element Plus
- CSS
- SCSS
- Flexbox
- Grid
- CSS Variables
- 响应式布局
- 暗色主题
- 自定义标题栏
- 桌面应用布局
- 动画
- 组件样式隔离

## 4.11 常用 Rust 库与生态

整理适合 Tauri 桌面应用开发的 Rust 常用库。

至少包括以下类别：

| 类别 | 推荐关注 |
|---|---|
| 异步运行时 | Tokio |
| 序列化 | Serde、serde_json |
| HTTP | reqwest |
| 数据库 | SQLx、rusqlite |
| 日志 | tracing、tracing-subscriber |
| 错误处理 | anyhow、thiserror |
| 时间 | chrono、time |
| 配置 | config、toml |
| 并发 | crossbeam、parking_lot |
| 文件系统 | walkdir、notify |
| 命令行 | clap |
| 正则表达式 | regex |
| 加密 | ring、RustCrypto 生态 |
| UUID | uuid |
| 压缩 | zip、flate2 |
| 进程 | sysinfo |
| Windows API | windows-rs |
| Windows 注册表 | winreg |
| 剪贴板 | arboard |
| 文件监控 | notify |
| 数据结构 | indexmap、dashmap |

对每个库说明：

- 用途
- 适用场景
- 安装方式
- 基础 API
- 常用方法
- 示例代码
- 与 Tauri 的结合方式
- 替代方案
- 维护状态与兼容性

不要盲目堆积依赖，需要说明哪些库适合使用，哪些功能 Tauri 自身已经提供。

## 4.12 常用前端库

整理 Tauri 项目中经常使用的前端库。

包括但不限于：

| 类别 | 推荐库 |
|---|---|
| UI 组件 | Element Plus、Naive UI、Arco Design |
| 状态管理 | Pinia、Zustand |
| 路由 | Vue Router、React Router |
| HTTP | Axios、ofetch |
| 请求状态 | TanStack Query |
| 工具函数 | VueUse、Lodash |
| 表单 | VeeValidate、Zod |
| 数据校验 | Zod |
| 日期 | Day.js、date-fns |
| 图表 | ECharts |
| Markdown | markdown-it |
| 编辑器 | Monaco Editor、CodeMirror |
| 虚拟列表 | TanStack Virtual |
| 动画 | Motion |
| CSS | Tailwind CSS 4 |
| 图标 | Lucide |
| 拖拽 | VueDraggable |

需要说明它们是否适合 Tauri，以及是否存在更合适的原生插件或替代方案。

## 4.13 数据库与本地存储

深入讲解桌面应用的数据存储方案。

包括：

- SQLite
- Tauri SQL Plugin
- SQLx
- rusqlite
- 数据库初始化
- 数据库迁移
- Repository 模式
- 数据访问层
- CRUD
- 事务
- 并发访问
- 数据库连接池
- WAL 模式
- 数据备份
- 数据恢复
- 数据库加密
- 用户配置存储
- JSON 配置
- TOML 配置
- LocalStorage
- IndexedDB
- Tauri Store Plugin
- Stronghold

需要比较不同存储方案的优缺点，并提供实际项目推荐架构。

## 4.14 Windows 桌面系统集成

由于 Windows 是重点开发平台，需要单独建立完整的 Windows 专项知识。

包括：

- Windows 桌面应用基础
- WebView2
- Windows API
- windows-rs
- 注册表
- 文件系统
- 文件关联
- 右键菜单
- 开机启动
- 单实例
- 系统托盘
- 系统通知
- 全局快捷键
- 剪贴板
- 进程管理
- 服务管理
- 系统信息
- 电源管理
- 窗口管理
- DPI 与高分屏
- 多显示器
- 系统主题
- Windows Hello（适用时）
- UAC
- 管理员权限
- 安装包
- 应用签名
- 卸载程序

重点讲解如何在 Tauri Rust 后端中调用 Windows API，以及如何将 Windows 专属功能封装为独立模块。

## 4.15 macOS 与 Linux 适配

不能只考虑 Windows。

macOS 需要覆盖：

- WKWebView
- 应用 Bundle
- Info.plist
- 代码签名
- 公证
- DMG
- 权限声明
- 系统托盘
- 系统通知
- 沙盒限制

Linux 需要覆盖：

- WebKitGTK
- 系统依赖
- GTK
- AppImage
- deb
- rpm
- 文件权限
- 桌面入口
- 系统托盘

说明不同平台的功能差异、编译环境、依赖和兼容性问题。

## 4.16 应用架构设计

这是工作区的重要部分，需要帮助 AI 设计可维护的真实桌面应用，而不是将所有代码堆积在一个文件中。

包括：

- 分层架构
- 模块化架构
- Clean Architecture
- DDD 基础
- MVVM 思想
- Repository 模式
- Service 模式
- DTO
- 依赖注入
- 事件驱动
- 状态管理
- 前后端职责划分
- Rust 模块组织
- Vue 组件组织
- React 组件组织
- 业务逻辑与 UI 分离
- 数据访问层
- 配置管理
- 日志模块
- 错误处理模块
- 任务调度模块
- 后台任务管理
- 插件化架构

提供适用于中小型 Tauri 桌面应用的推荐项目架构，以及大型项目的扩展方案。

特别讲解如何避免：

- 将全部业务逻辑写在 Command 中。
- 将全部状态放入全局 Mutex。
- 前端直接承担复杂系统业务。
- IPC 接口过度碎片化。
- Rust 后端与 Vue 页面严重耦合。
- 数据库操作散落在各个业务模块中。

## 4.17 测试与调试

包括：

### Rust 测试

- cargo test
- 单元测试
- 集成测试
- Mock
- 错误测试
- 异步测试
- Tokio Test
- Rust 后端测试

### 前端测试

- Vitest
- Vue Test Utils
- React Testing Library
- TypeScript 类型检查
- ESLint
- Prettier

### Tauri 调试

- Tauri DevTools
- Chrome DevTools
- WebView2 调试
- Rust 日志
- tracing
- 控制台日志
- IPC 调试
- Command 调试
- 窗口调试
- 插件调试
- 权限问题排查
- Release 模式问题排查

### 测试策略

- 后端逻辑独立测试
- 前端组件测试
- IPC 集成测试
- 数据库测试
- 跨平台测试
- 打包后验证
- 安装包验证

不使用 Playwright 作为默认测试方案。优先使用适合实际项目的 Rust 测试、Vitest 和其他必要工具。

## 4.18 性能优化

包括：

- 应用启动速度
- Rust 编译优化
- 前端资源优化
- WebView 性能
- 内存使用
- CPU 使用
- IPC 通信开销
- 大文件处理
- 后台任务
- 异步任务
- 数据库性能
- 前端渲染性能
- 窗口创建开销
- 资源加载
- 依赖体积
- Release 配置
- 符号剥离
- 二进制体积优化

讲解如何定位性能问题，而不是盲目进行优化。

## 4.19 打包、签名、发布与更新

完整覆盖 Tauri 的应用发布流程。

包括：

- Debug 构建
- Release 构建
- Windows MSI
- NSIS 安装包
- macOS DMG
- macOS App Bundle
- Linux AppImage
- deb
- rpm
- 应用图标
- 安装目录
- 安装参数
- 安装包资源
- 应用签名
- Windows 代码签名
- macOS 代码签名
- macOS 公证
- 版本管理
- 自动更新
- updater 插件
- 更新服务器
- 更新签名
- 增量更新（如适用）
- GitHub Releases
- CI/CD
- GitHub Actions
- 多平台构建

提供 Windows 为主、macOS 和 Linux 为补充的发布实践。

---

# 五、AI 开发工作流与工具

除了技术知识，还需要专门生成 AI 开发辅助能力。

## 5.1 官方资料与信息检索

优先收集以下官方资源：

- Tauri 官方文档：https://v2.tauri.app/
- Tauri 官方仓库：https://github.com/tauri-apps/tauri
- Tauri 官方插件：https://github.com/tauri-apps/plugins-workspace
- Tauri 官方示例：https://github.com/tauri-apps/tauri
- Rust 官方文档：https://doc.rust-lang.org/
- Cargo 官方文档：https://doc.rust-lang.org/cargo/
- Vue 官方文档：https://vuejs.org/
- React 官方文档：https://react.dev/
- TypeScript 官方文档：https://www.typescriptlang.org/docs/
- Vite 官方文档：https://vite.dev/
- pnpm 官方文档：https://pnpm.io/
- Tailwind CSS 官方文档：https://tailwindcss.com/
- Element Plus 官方文档：https://element-plus.org/

可以根据实际知识需要增加其他官方资料。

要求：

1. 优先使用官方文档。
2. 优先使用官方仓库中的示例。
3. 对关键 API 保留官方文档链接。
4. 记录文档对应的版本。
5. 避免将过时的博客文章作为主要依据。
6. 对存在争议的实现方式，说明不同方案的优缺点。

## 5.2 常用开发工具

整理 Tauri 开发涉及的工具。

包括：

- Rustup
- Cargo
- Rustfmt
- Clippy
- rust-analyzer
- VS Code
- IntelliJ IDEA / RustRover
- Visual Studio Build Tools
- WebView2
- Node.js
- pnpm
- Vite
- Chrome DevTools
- Windows Terminal
- PowerShell 7
- Git
- GitHub Actions
- SQLite Browser
- DB Browser for SQLite
- cargo-watch（确认维护状态后推荐）
- cargo-expand
- cargo-tree
- cargo-audit
- cargo-deny
- cargo-nextest
- cargo-llvm-cov

说明每个工具的用途、安装方式、常用命令、典型使用场景。

## 5.3 MCP 与 AI 辅助开发

调查并整理适合 Tauri 开发的 MCP 工具与 AI 开发辅助工具。

关注：

- Chrome DevTools MCP
- 文件系统 MCP
- Git MCP
- GitHub MCP
- SQLite MCP
- 代码搜索 MCP
- 文档检索 MCP
- 终端执行工具
- Rust 代码分析工具
- 前端调试工具

对于 MCP：

- 说明具体用途。
- 说明适用场景。
- 提供安装和配置方式。
- 标注官方地址。
- 区分 MCP 服务与普通 CLI 工具。
- 不要虚构不存在的 MCP。
- 不要为了数量堆积低质量工具。

---

# 六、Skill 设计要求

请根据 `gen-skill` 的实际能力，将工作区拆分成职责清晰、可以单独调用的 Skills。

建议至少包含以下方向：

1. `tauri-core`：Tauri 2 核心架构与基础开发。
2. `tauri-project`：项目创建、配置与目录结构。
3. `tauri-command`：Rust Command 与后端业务开发。
4. `tauri-ipc`：前后端 IPC 通信。
5. `tauri-plugin`：官方插件使用与自定义插件开发。
6. `tauri-security`：ACL、Capabilities、Permissions 与安全。
7. `tauri-window`：窗口、托盘、菜单与桌面交互。
8. `tauri-frontend`：Vue、React、TypeScript 与前端集成。
9. `tauri-database`：SQLite、本地存储与数据访问。
10. `tauri-windows`：Windows 系统集成。
11. `tauri-cross-platform`：macOS、Linux 跨平台适配。
12. `tauri-architecture`：桌面应用架构设计。
13. `tauri-debug`：调试、测试与问题排查。
14. `tauri-performance`：性能分析与优化。
15. `tauri-release`：打包、签名、发布与自动更新。

以上是建议方向，最终应结合 `gen-skill` 的设计方式合理拆分。

要求：

- 每个 Skill 都有明确职责。
- 不同 Skill 之间避免重复堆积知识。
- 需要有明确的触发场景和使用说明。
- 提供真实、可运行的示例。
- 需要有必要的交叉引用。
- 不要为了凑数量而拆分过度。
- 优先考虑 AI 实际使用时的检索效率。

---

# 七、文档质量要求

所有生成的知识文档都需要遵循以下标准。

## 7.1 内容要求

每个重要知识点尽量采用以下结构：

1. 概念介绍
2. 工作原理
3. 使用场景
4. 安装与配置
5. 基础用法
6. 完整代码示例
7. 常见问题
8. 错误排查
9. 最佳实践
10. 官方文档链接

不是每个小知识点都必须强行使用全部结构，但重要模块必须足够完整。

## 7.2 代码示例要求

1. 示例尽可能完整、可运行。
2. 标注代码所属文件。
3. 明确前端代码与 Rust 后端代码。
4. 给出必要的依赖。
5. 给出对应配置。
6. 说明代码执行流程。
7. 避免伪代码冒充完整实现。
8. 不使用过时 API。
9. 不省略关键权限配置。
10. 涉及不同版本时，分别标明版本差异。

例如，不能只展示前端 `invoke()`，却不提供对应的 Rust Command 注册代码。

## 7.3 知识准确性

特别注意：

- Tauri 1 与 Tauri 2 的 API 区别。
- 官方插件与第三方插件的区别。
- Rust 后端 API 与前端 JS API 的区别。
- Tauri 配置文件与 Cargo 配置的区别。
- Permissions 与 Capabilities 的关系。
- Debug 与 Release 的运行差异。
- 不同操作系统的实现差异。

如果某项知识无法确认，应明确说明待验证，不要编造内容。

---

# 八、工作区管理与生成规范

请结合 `gen-skill` 的实际能力生成工作区，不要擅自设计与工具不兼容的结构。

同时遵守以下要求：

### 8.1 工作区版本管理

生成 `AGENTS.md` 或该工具对应的主入口文件。

要求：

- 明确工作区名称。
- 明确工作区用途。
- 明确技术栈。
- 明确知识索引。
- 明确 Skill 调用规则。
- 明确技术版本基线。
- 明确 Rust 工作区的知识复用方式。
- 包含工作区版本号。

工作区版本号建议从 `1.0.0` 开始。

主入口文件标题必须包含版本号，例如：

`# Tauri AI Workspace v1.0.0`

后续更新知识时，需要同步更新版本号，并在更新记录中说明变化。

### 8.2 工作记录

生成 `worklog.md`，记录本次工作区生成过程。

至少记录：

- 新增文件
- 修改文件
- 删除文件
- 新增 Skill
- 新增知识模块
- 重要方法与 API
- 技术版本信息
- 尚未完成的内容
- 后续建议

以后每次维护工作区，都应该更新工作记录。

### 8.3 文件组织

- 优先使用 `gen-skill` 自身推荐的工作区结构。
- 避免在仓库根目录堆积大量无关 Markdown 文件。
- 将生成的知识、Skills、索引和辅助资料集中管理。
- 生成的缓存、临时文件和一次性产物应妥善管理。
- 不要随意覆盖现有文件。
- 不要删除现有项目资料。
- 避免重复生成相同内容。

如果需要生成辅助脚本：

- 只有能够重复使用的脚本才保留。
- 一次性脚本执行完成后删除。
- 脚本应有明确用途和使用说明。

### 8.4 文档规模

尽可能保证知识体系完整，但不要单纯追求 Markdown 文件数量。

如果某个文档超过 1000 行：

- 暂停继续扩展该文档。
- 评估是否需要拆分。
- 如果拆分会影响整体结构，应先向我说明并征求意见。
- 不要为了满足行数限制而机械拆分。

---

# 九、生成过程与执行要求

请按照以下顺序执行。

### 第一阶段：环境与现状检查

1. 检查当前 AI 工作区。
2. 确认 `gen-skill` Skill 的使用说明。
3. 检查当前工作区是否已经存在 Tauri 相关知识。
4. 识别现有 Rust AI 工作区的位置及知识范围。
5. 评估可以复用的 Rust 知识。
6. 检查当前已有的 Skill、文档和目录结构。
7. 制定合理的工作区生成计划。

### 第二阶段：资料收集

1. 查阅 Tauri 2 官方文档。
2. 查阅官方插件文档。
3. 查阅官方示例。
4. 查阅 Rust 相关官方文档。
5. 查阅 Vue、React、TypeScript 等前端官方文档。
6. 收集常用库和工具的官方资料。
7. 核对 API 与版本兼容性。

### 第三阶段：生成工作区

1. 使用 `gen-skill` 生成工作区。
2. 创建主入口文档。
3. 创建知识索引。
4. 创建专项 Skills。
5. 整理命令速查文档。
6. 整理常用库与工具文档。
7. 整理代码示例。
8. 整理问题排查文档。
9. 建立与 Rust 工作区的知识关联。

### 第四阶段：质量检查

生成后进行检查：

- 是否存在缺失的知识模块。
- 是否存在重复文档。
- 是否存在过时 API。
- 是否存在错误命令。
- 是否存在无法运行的代码。
- 是否存在缺少权限配置的示例。
- 是否存在错误的版本依赖。
- Skills 是否具备明确的触发条件。
- 文档之间的引用是否正确。
- 主入口是否能够正确引导 AI 使用知识库。

### 第五阶段：完成报告

完成后输出：

1. 工作区实际目录。
2. 工作区版本。
3. 生成的文件结构。
4. 生成的 Skills 清单。
5. 已覆盖的知识模块。
6. 复用的 Rust 知识。
7. 重要技术资料来源。
8. 质量检查结果。
9. 尚未完成的事项。
10. 后续维护建议。

---

# 十、最终目标

最终生成的不是一份简单的 Tauri 学习笔记，而是一套可以长期辅助 AI 开发真实桌面应用的完整知识工作区。

我希望 AI 在使用这套工作区后，能够独立完成：

- 创建完整的 Tauri 2 项目。
- 将现有 Vue / React 项目移植为 Tauri 桌面应用。
- 使用 Rust 编写规范的后端业务逻辑。
- 设计前后端 IPC 通信。
- 开发和使用 Tauri 插件。
- 设计安全的权限配置。
- 开发多窗口桌面应用。
- 集成 SQLite 和本地存储。
- 调用 Windows API 实现系统功能。
- 解决跨平台兼容问题。
- 进行性能优化。
- 编写测试。
- 构建、签名和发布完整的桌面应用。

**最重要的是：这套工作区必须以真实项目开发为导向。**

不要只会解释 API，还要能够指导 AI 如何选择技术方案、如何组织代码、如何排查问题，以及如何将一个桌面应用从零开发到最终发布。

请现在开始检查环境、阅读 `gen-skill` 的使用说明，并按照以上目标实际生成工作区。