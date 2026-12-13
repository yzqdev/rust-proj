# starward-tauri 已知坑

> 初始创建：2026-12-13。暂无本项目专属坑。

## 记录格式

### YYYY-MM-DD 一句话现象

- 现象：
- 原因：
- 解决方式：

### 2026-12-13 pnpm 12.18 放行构建脚本使用 allowBuilds 映射

- 现象：`pnpm install` 报 `ERR_PNPM_IGNORED_BUILDS`，`@parcel/watcher` 构建脚本被拦截；写成 `onlyBuiltDependencies: ['@parcel/watcher']` 无效。
- 原因：本机 pnpm 12.18.0 实际读取 `pnpm-workspace.yaml` 的 `allowBuilds` 映射格式。
- 解决方式：写 `allowBuilds:` 下 `'@parcel/watcher': true`、`esbuild: true` 后重新安装。

### 2026-12-13 官方 README 截图扩展名与实际格式不符

- 现象：下载 `github.com/user-attachments/assets/d1704d44...` 得到的文件名为 `.png`，实际是 WebP（1778×1001），Read 工具无法直接转码显示。
- 原因：GitHub user-attachments 对图片扩展名和编码不做一致保证。
- 解决方式：用 ImageMagick `magick` 转码缩放到 1200×676 PNG 后再查看；参考副本保存在 `.ai-workspace/references/`。

### 2026-12-13 CUA 按名称绑定 Starward 会误启动系统原版应用

- 现象：`agent.computerUse.getApp({name:'Starward'})` 启动/匹配到 `D:\programs\Starward\app-0.18.2\Starward.exe`（“Starward · Update”），而非 Tauri 新项目。
- 原因：系统已安装原版 Starward，名称完全匹配；Tauri 新项目 exe 名为 `starward-tauri.exe`，窗口标题也是 `Starward`。
- 解决方式：CUA 必须用 `getApp({pid})` 精确绑定新项目进程；不要按 name 绑定。该误启动的原版进程未由本任务关闭，如需关闭必须征得用户确认。

### 2026-12-13 seed 覆盖导致所有游戏版本显示 5.5.0

- 现象：运行态首页所有游戏版本都显示 5.5.0。
- 原因：最初 seed 用 `INSERT OR IGNORE`，随后 `UPDATE ... SET version=COALESCE(version,'5.5.0')` 把已有游戏版本全写成 5.5.0；后续 seed 修改不会修正非空错误值。
- 解决方式：seed 改为 `ON CONFLICT DO UPDATE`，仅当版本为空时填默认值，保留真实检测版本；删除本次会话生成的测试 DB 让其重建。

### 2026-12-13 Cargo 镜像吊销检查问题继续规避

- 现象：全局镜像配置可能导致 Schannel `CRYPT_E_REVOCATION_OFFLINE`。
- 原因：本机吊销服务器脱机，镜像索引滞后。
- 解决方式：本项目 Rust 检查/构建使用独立 `CARGO_HOME=.ai-workspace/cache/cargo-home` 与 `CARGO_HTTP_CHECK_REVOKE=false`，不修改全局配置。
