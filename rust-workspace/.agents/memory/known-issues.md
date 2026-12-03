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

### 2026-11-27 Tauri 2 Windows 构建缺少 icon.ico

- 现象：`cargo build --manifest-path src-tauri/Cargo.toml` 失败，报 `F:\...\src-tauri\icons/icon.ico not found; required for generating a Windows Resource file during tauri-build`。
- 原因：`tauri-build` 在 Windows 上必须生成资源文件，即使 `bundle.active = true` 且开发模式也需要 `icon.ico`；`tauri.conf.json` 的 `bundle.icon: []` 不满足要求。
- 解决方式：提供 `src-tauri/icons/icon.svg`，运行 `npx tauri icon src-tauri/icons/icon.svg --output src-tauri/icons` 生成全套图标，并在 `tauri.conf.json` 的 `bundle.icon` 列出 `32x32.png`、`128x128.png`、`128x128@2x.png`、`icon.icns`、`icon.ico`。

### 2026-11-27 TypeScript 项目引用配置禁止 noEmit

- 现象：`vue-tsc --noEmit` 报 `TS6310: Referenced project 'tsconfig.node.json' may not disable emit`。
- 原因：`tsconfig.json` 通过 `references` 引用 `tsconfig.node.json`，被引用的项目设置 `noEmit: true` 违反 TypeScript 组合项目规则。
- 解决方式：从 `tsconfig.node.json` 移除 `noEmit: true`，保留 `composite: true`；由根 `tsconfig.json` 控制整体不输出。

### 2026-11-27 pnpm 12 安装依赖报 ERR_PNPM_IGNORED_BUILDS

- 现象：`pnpm install` 安装 Vite 项目依赖时失败，提示 `ERR_PNPM_IGNORED_BUILDS: Ignored build scripts: esbuild@0.25.12`。
- 原因：pnpm 12 默认拒绝未审批的依赖安装脚本；esbuild 的 postinstall 用于下载/链接原生二进制。
- 解决方式：在项目内运行 `pnpm approve-builds esbuild`，生成 `pnpm-workspace.yaml` 中的 `allowBuilds: { esbuild: true }`，之后 `pnpm install` 正常。也可 `pnpm approve-builds --all` 一次性放行全部，但应按需放行。

### 2026-11-27 Tauri 应用 crate 的 cargo test 在 Windows 启动失败（0xC0000139）

- 现象：`cargo test` 编译完成后运行测试 exe 立即退出，退出码 `0xC0000139`（STATUS_ENTRYPOINT_NOT_FOUND），无法执行任何测试。
- 原因：Tauri 应用 crate 链接 WebView2 / wry 相关动态入口，测试二进制在没有相应运行环境的目录中无法解析入口点；与本机 WebView2 是否安装无关。
- 解决方式：把业务逻辑拆到不依赖 Tauri 的独立 crate（如 `src-tauri/core`，`cargo test -p <core>` 正常）；应用 crate 设置 `[lib] test = false` 与 `[[bin]] test = false`，测试集中在 core。

### 2026-11-27 移除 Tauri 插件后 capabilities 未同步导致构建失败

- 现象：移除 `tauri-plugin-opener` 依赖后，`tauri build` 报 `Permission opener:default not found, expected one of core:default, ...`。
- 原因：`src-tauri/capabilities/default.json` 仍引用已卸载插件的权限标识。
- 解决方式：同步删除对应权限项；只保留实际安装的插件权限（如 `core:default`、`dialog:default`）。

### 2026-11-27 pnpm 12 修改依赖版本范围后 install 报 ERR_PNPM_OUTDATED_LOCKFILE

- 现象：手动修改 `package.json` 中的依赖范围后执行 `pnpm install`，报 `Cannot install with "frozen-lockfile" because pnpm-lock.yaml is not up to date`。
- 原因：pnpm 12 默认按 frozen-lockfile 安装，锁文件中的 specifier 与 package.json 不一致时直接失败。
- 解决方式：先执行 `pnpm install --no-frozen-lockfile` 更新锁文件，再恢复常规安装；不要手工改锁文件。

### 2026-11-27 pnpm add 保留旧依赖范围导致 lucide-vue-next 装到已废弃 1.0.0

- 现象：项目原先声明 `lucide-vue-next@^1.0.0` 时，执行 `pnpm add lucide-vue-next@^0.577.0` 仍提示废弃 1.0.0，`package.json` 范围未按预期变化。
- 原因：pnpm 对已有依赖范围与新范围的处理与预期不符（保留旧 specifier），导致解析到废弃版本。
- 解决方式：直接编辑 `package.json` 将范围改为 `^0.577.0`，再 `pnpm install --no-frozen-lockfile`；安装后用 `pnpm list lucide-vue-next` 复核实际版本。

### 2026-11-27 structuredClone 无法克隆 Vue 响应式 Proxy

- 现象：Vue/Pinia 代码中对 `store.config`、表格行等响应式对象调用 `structuredClone`，运行时抛 `DataCloneError: #<Object> could not be cloned`；TypeScript / 构建阶段不报错。
- 原因：`structuredClone` 使用结构化克隆算法，不支持 Proxy exotic object；Pinia 的 state 与 computed 数组元素均为响应式 Proxy。
- 解决方式：对 JSON 兼容数据改用 JSON 往返深拷贝（`JSON.parse(JSON.stringify(value))`），或先 `toRaw`；本项目统一封装为 `src/lib/clone.ts` 的 `cloneData`。

### 2026-11-27 Windows GUI 程序运行期显示控制台

- 现象：Tauri release 程序使用 `windows_subsystem = "windows"`，启动时没有控制台，设置里需要“显示控制台”并实时输出后端日志。
- 原因：GUI 进程启动时无控制台，Rust 标准输出可能缓存无效句柄，直接 `println!` 不可靠；另外不能无条件 `FreeConsole`，否则可能影响从外部终端启动的场景。
- 解决方式：用 Win32 `AllocConsole` 创建控制台，按行 `GetStdHandle(STD_OUTPUT_HANDLE)` + `WriteConsoleW` 输出 UTF-16 文本（中文安全）；记录控制台是否由本程序分配，仅对自有控制台调用 `FreeConsole`。设置持久化到 `showConsole`，启动与保存时应用。

### 2026-11-27 Vite 7 加载 wasm-pack bundler 产物需要 vite-plugin-wasm

- 现象：`vite build` 对 wasm-pack `--target bundler` 生成的 `.wasm` 导入报 `[vite:wasm-fallback] ESM integration proposal for Wasm is not supported currently`。
- 原因：Vite 7 默认不直接支持 wasm-bindgen bundler 产物的 WebAssembly ESM 导入。
- 解决方式：前端项目安装 `vite-plugin-wasm`，在 `vite.config.ts` 的 `plugins` 中加入 `wasm()`；`npm test`、`npx tsc --noEmit`、`npm run build` 后通过。

### 2026-11-27 pnpm 12 需要 pnpm-workspace.yaml 显式放行依赖构建脚本

- 现象：在 `json-to-toml/web` 执行 `pnpm install` 报 `ERR_PNPM_IGNORED_BUILDS: Ignored build scripts: esbuild@0.28.2`，升级 Vite 8 后新增 `@parcel/watcher@2.6.0`。
- 原因：pnpm 12 默认拒绝未审批的依赖安装脚本；esbuild 与 `@parcel/watcher` 的 postinstall/install 用于准备原生二进制或本地构建产物。
- 解决方式：在 `web/pnpm-workspace.yaml` 中写入 `allowBuilds: { esbuild: true, '@parcel/watcher': true }`，然后 `pnpm install --no-frozen-lockfile`。已验证通过。不要写 `packageManager: pnpm@12.18.0` 到该文件，pnpm 会忽略该字段并告警；版本写在 `package.json` 的 `packageManager`。


### 2026-11-30 vite-plugin-wasm 在 vitest/Node 环境初始化 wasm 失败

- 现象：在 vitest（environment: node）中通过 vite-plugin-wasm 加载 wasm-pack bundler 产物报 `TypeError: The argument 'filename' must be a file URL object... Received 'file:///__vite-plugin-wasm-helper'`，插件 helper 无法在 Node 中解析。
- 原因：vite-plugin-wasm 3.6.0 的运行时 helper 依赖浏览器/打包器行为，Node 环境下 `import.meta.url` 解析失败。
- 解决方式：Node 侧集成测试绕过该插件，直接 import wasm-pack `--target web` 产物，`readFile` 读取 `.wasm` 后以 `init("data:application/wasm;base64,...")` 显式初始化（Node fetch 支持 data URL）；前端浏览器路径仍正常使用 bundler 产物 + vite-plugin-wasm。见 klee `sql-tools/web`、`qr-tools/web` 的 `tests/wasm.integration.test.ts`。

### 2026-11-30 sqlformat 0.5 的 lines_between_queries 未产生空行

- 现象：`FormatOptions { lines_between_queries: 1 }` 格式化 `select 1; select 2`，语句间只输出单个换行，没有空行。
- 原因：未深究（0.5 重构后字段行为与文档描述可能不一致）。
- 解决方式：不依赖该字段表达空行语义；SQL 工具示例的测试只断言语句均被格式化，不断言空行。
