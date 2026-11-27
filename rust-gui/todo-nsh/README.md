# Todo NSH

基于 [Native Shell](https://nsh.dev/zh-CN/) v0.7.2 的 Todo 桌面应用，使用官方 `examples/tasks` 架构：TSX + signal + NavStack，数据保存在 Native Shell 的 `Storage` 中。

## 命令脚本

项目内置 PowerShell 7 命令脚本，封装开发、检查、测试、构建、打包与启动：

```bash
pwsh scripts/nsh-tool.ps1 help
pwsh scripts/nsh-tool.ps1 doctor
pwsh scripts/nsh-tool.ps1 dev
pwsh scripts/nsh-tool.ps1 check
pwsh scripts/nsh-tool.ps1 test
pwsh scripts/nsh-tool.ps1 build
pwsh scripts/nsh-tool.ps1 package -Target windows
pwsh scripts/nsh-tool.ps1 package -Target web -Out .nsh/out/web
pwsh scripts/nsh-tool.ps1 start -Target windows
pwsh scripts/nsh-tool.ps1 clean
```

也可使用 npm 快捷命令（内部调用 PowerShell 脚本）：

```bash
npm run dev
npm run check
npm run test
npm run build
npm run package:win
npm run package:web
npm run start
npm run clean
npm run doctor
```

脚本优先使用 PATH 中的 `nsh`（当前为 `C:\Users\yanni\AppData\Local\nsh\bin\nsh.exe`）；找不到时回退到本机已下载的 CLI：

```text
F:/rust-proj/rust-workspace/.ai-workspace/extracted/nsh-v0.7.2/nsh/bin/nsh.exe
```

可通过 `-Nsh <path>` 或环境变量 `NSH_CLI` 覆盖。脚本可放在项目根目录或 `scripts/` 子目录，均能自动定位项目根目录。

## 运行

```bash
nsh run F:/rust-proj/rust-gui/todo-nsh
```

## 测试

```bash
nsh test F:/rust-proj/rust-gui/todo-nsh
```

## 功能

- 新增、完成、删除待办事项
- 删除前系统确认对话框
- 本地持久化（`Storage`，Windows 下位于 `%APPDATA%/com.example.todo-nsh/storage.json`）
- 桌面窗口 + 移动端页面导航适配
