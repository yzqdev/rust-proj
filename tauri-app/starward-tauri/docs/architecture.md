# Starward Tauri Edition 架构

> 创建：2026-12-13。

## 1. 技术栈

- 前端：Vue 3.5 / TypeScript 5.9 / Vite 8 / Vue Router 4 / Pinia 4 / Sass。
- 后端：Rust 1.100 / Tauri 2 / rusqlite bundled / tracing / thiserror / windows crate（Windows 专用）。
- 数据：独立 SQLite `starward.db`，位于 `%APPDATA%\starward-tauri\`；WAL；schema_meta 版本表；迁移从 v1 起。
- 包管理：pnpm 12.18.0；`@tauri-apps/cli` 为 devDependency，使用 `pnpm tauri`。

## 2. 目录结构

```text
starward-tauri/
├── src/                          # Vue 前端
│   ├── assets/                   # 图片、字体、图标
│   ├── components/               # 通用控件
│   ├── features/                 # 按业务模块拆分的组件
│   ├── router/                   # Vue Router 路由表
│   ├── stores/                   # Pinia 状态
│   ├── styles/                   # 全局 SCSS、主题、变量
│   ├── types/                    # TS 类型与 invoke 封装
│   └── views/                    # 页面级组件
├── src-tauri/
│   ├── src/
│   │   ├── application/          # AppState、启动配置、窗口状态
│   │   ├── commands/             # Tauri commands（按模块继续拆分）
│   │   ├── services/             # 业务服务
│   │   ├── repositories/         # 数据访问封装
│   │   ├── models/               # DTO/实体
│   │   ├── database/             # 连接、迁移
│   │   ├── platform/windows/     # Windows API 封装
│   │   ├── events/               # Tauri events 定义
│   │   └── errors/               # 统一错误类型
│   ├── capabilities/main.json
│   ├── tauri.conf.json
│   └── Cargo.toml
├── docs/                         # 产品与迁移文档
└── .ai-workspace/                # 中间产物（Git 忽略）
```

## 3. 前后端职责

### Vue

- 页面渲染、导航、表单、列表、图表、弹窗、菜单、动画、通知。
- 通过 `src/types/ipc.ts` 统一调用 Tauri commands，禁止散落 `invoke` 字符串。
- Placeholder 页面保留原版布局、控件和模拟数据，并显示明确状态标识。

### Rust

- 文件系统、游戏路径/进程、注册表、下载与后台任务、SQLite、窗口与托盘、系统通知。
- 命令只做参数校验和调用 service；service 不依赖窗口；repository 不写业务判断。
- Windows 专用代码集中在 `platform/windows/`，跨平台入口在 service 层做条件编译。

## 4. 数据模型映射

原版 21 个迁移的表包括：`KVT`、`GameAccount`、`GachaLogUrl`、各游戏 gacha item/info、gacha query、playtime、`Setting`、`GameRecordUser/Role`、各 record endgame 表等。

新项目初期表：`schema_meta`、`games`、`play_sessions`、`settings`、`screenshots`、`gacha_records`。

迁移策略：

1. 不复制原版用户数据文件；新项目使用独立目录。
2. 保留核心语义：设置 KVT、游戏、时长会话、抽卡记录、截图索引。
3. schema_meta 记录版本；每次 schema 变化写一条向后兼容迁移，不修改历史迁移。
4. Placeholder 数据必须带 `source = 'mock'` 或仅存在前端，真实表不允许混入模拟行。

## 5. 窗口与主题

- 主窗口无边框，`decorations: false`；前端自定义标题栏。
- 拖拽必须显式 `core:window:allow-start-dragging`，且拖拽在 `mousedown` 中启动（本机已知坑）。
- 视觉变量集中在 `src/styles/_tokens.scss`：背景、玻璃层、文字、米色主按钮、导航宽 56px、圆角、阴影。
- 原版 Mica/Acrylic 和 Win2D 特效在首版用 CSS backdrop-filter / 半透明层近似。

## 6. 权限与安全

- Capability 按最小权限：窗口控制、dialog open/save、有限 fs、opener、shell open/spawn。
- 敏感凭据不得明文写入设置或日志文件；后续使用 DPAPI/Credential Manager。
- 外部 URL 仅在独立 WebviewWindow 打开，不混入主窗口导航。
- 危险文件操作（删除游戏目录、清空用户数据、卸载）必须前端二次确认并限制路径。

## 7. 验证命令

```bash
cd F:/rust-proj/tauri-app/starward-tauri
pnpm install
pnpm build
cd src-tauri
cargo check
cd ..
pnpm tauri dev
pnpm tauri build
```
