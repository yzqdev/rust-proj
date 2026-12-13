# starward-tauri 长期知识

> 初始创建：2026-12-13。

## 项目背景

- 目标：将 `F:\tools\Starward` 复刻为 Tauri 2 Windows 桌面应用。
- 新项目路径：`F:\rust-proj\tauri-app\starward-tauri`。
- 原项目路径：`F:\tools\Starward`，只读参考，严禁修改。

## 已确认的环境事实

- Node 26.13.0 / pnpm 12.18.0 / rustc 1.100.0 / cargo 1.100.0。
- Tauri CLI 未全局安装，使用项目内 `pnpm tauri`。
- 本机代理输出为 `http://127.0.0.1:7897`。

## 原项目已确认事实

- `Starward.csproj` 目标框架 `net10.0-windows10.0.26100.0`，依赖 WinUI 3 / WindowsAppSDK 1.8.260804001。
- 原项目使用 Microsoft.Data.Sqlite、Dapper、Serilog、CommunityToolkit.Mvvm/WinUI、Vanara PInvoke，以及 Starward.Assets/Codec/GameInput/NativeLib/Win2D 等专用包。
- 解决方案含 C++ 启动器 `Starward.Launcher`、gRPC 项目 `Starward.RPC`、安装器项目和多个本地化项目。
- 本地无 `Starward.exe`、MSIX 或构建目录；无法直接运行原版截图，UI 依据将以源码、README 远程截图说明和 XAML 为准。
- 资源包 `Starward.Assets` 不在源码树内；源码树本身仅少量 ico/png，主要是 C#、XAML、resx。

## 技术约定

- 必须独立数据目录，不覆盖原版 Starward 配置、数据库和用户数据。
- 功能无法直接迁移时保留完整 UI 和结构化 Placeholder，禁止删除功能或统一 Coming Soon。
- 所有业务与系统能力放 Rust 后端，前端只负责渲染、导航、表单、展示和状态。

## 待验证

- 原版页面数量、窗口尺寸、资源规格、数据库 schema、本地化语言范围。
- 可复用资源许可与版权声明范围。
