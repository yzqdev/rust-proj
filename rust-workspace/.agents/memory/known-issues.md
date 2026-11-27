# 已知坑记录

记录开发过程中踩过的坑。开始新任务前先查看本文件，避免重复踩坑。

## 记录格式

### YYYY-MM-DD 一句话现象

- 现象：
- 原因：
- 解决方式：

### 2026-11-27 通过 Git Bash 调用 pwsh 时出现 PSReadLine/Puppy 提示

- 现象：`pwsh scripts/nsh-tool.ps1 ...` 的输出前出现 `PSReadLine 预测功能未启用` 警告和 `Puppy module loaded` 提示，但命令退出码为 0，功能正常。
- 原因：当前 pwsh 用户 profile 在重定向/非交互输出环境下加载模块；不是脚本错误。
- 解决方式：保持脚本用 `pwsh` 7.x 执行；验证时以退出码和命令输出为准。如需消除提示，可另行调整用户 profile，但当前任务不修改用户级配置。
