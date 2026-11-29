---
name: tauri-project
description: Tauri 2 项目创建、初始化、目录结构与配置组织。当需要新建 Tauri 项目、把现有 Vue/React 项目接入 Tauri、理解 src-tauri 目录结构、修改 tauri.conf.json、Cargo.toml 或 capabilities 文件时使用。
---

# 项目创建与配置

## Overview

Tauri 项目不是"一个 Rust 项目"，而是"前端工程 + `src-tauri` Rust 工程"的组合。前端负责构建静态资源，Tauri 在开发时加载开发服务器、打包时嵌入构建产物。两条工具链（pnpm 与 cargo）通过 `tauri.conf.json` 的 `build` 段连接。

## 新建项目

官方脚手架：

```powershell
pnpm create tauri-app
```

交互项通常包括：

- 项目名
- 包管理器：`pnpm`
- 前端框架：`Vue` / `React` / `Svelte` / 原生
- 语言：TypeScript / JavaScript（按模板）

生成后的典型结构：

```text
my-app/
├── src/                     # 前端源码
├── src-tauri/
│   ├── Cargo.toml
│   ├── build.rs
│   ├── tauri.conf.json
│   ├── capabilities/
│   │   └── default.json
│   ├── icons/
│   └── src/
│       ├── main.rs          # 调用 lib.rs 的 run()
│       └── lib.rs           # Builder、命令、插件
├── package.json
├── vite.config.ts
└── tsconfig.json
```

创建后的第一步：

```powershell
cd my-app
pnpm install
pnpm tauri dev
```

## 接入现有 Vue / React 项目

已有前端工程时，不必重新创建：

```powershell
pnpm add -D @tauri-apps/cli@latest
pnpm tauri init
```

`init` 会询问：

| 问题 | 常见回答 |
|---|---|
| App name | 与产品名一致 |
| Window title | 窗口默认标题 |
| Frontend dist | `../dist`（Vite 默认输出） |
| Frontend dev server URL | `http://localhost:1420`（或项目实际端口） |
| Frontend dev command | `pnpm dev` |
| Frontend build command | `pnpm build` |

`init` 之后检查：

1. `src-tauri/tauri.conf.json` 的 `devUrl` 与 Vite 端口一致。
2. `frontendDist` 指向真实构建目录。
3. `beforeDevCommand` / `beforeBuildCommand` 能在前端目录正常执行。
4. `src-tauri/Cargo.toml` 中 `tauri` 与 `tauri-build` 为 2.x。
5. `capabilities/default.json` 存在且包含 `core:default`。

Vite 项目建议的配置：

```ts
// vite.config.ts
import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";

export default defineConfig({
  plugins: [vue()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**"] },
  },
});
```

`strictPort` 让端口冲突直接失败，避免 Tauri 加载到错误端口；忽略 `src-tauri` 可减少无意义的重启。

## src-tauri 目录详解

| 路径 | 作用 | 是否手改 |
|---|---|---|
| `Cargo.toml` | Rust 依赖、features、release profile | 是 |
| `build.rs` | 调用 `tauri_build::build()`，处理权限与资源 | 通常不改 |
| `tauri.conf.json` | 应用配置 | 是 |
| `capabilities/*.json` | 权限声明 | 是 |
| `permissions/*.toml` | 自定义权限（插件或应用级） | 按需 |
| `icons/` | 打包图标 | 由 `tauri icon` 生成 |
| `src/main.rs` | 桌面入口，调用 `run()` | 少量 |
| `src/lib.rs` | Builder、命令注册、插件初始化 | 是 |
| `gen/schemas/` | 构建生成的权限 schema | 否，自动生成 |
| `target/` | Rust 构建产物 | 否 |

`Cargo.toml` 关键点：

```toml
[package]
name = "my-app"
version = "0.1.0"
edition = "2021"

[lib]
name = "app_lib"
crate-type = ["staticlib", "cdylib", "rlib"]

[build-dependencies]
tauri-build = { version = "2", features = [] }

[dependencies]
tauri = { version = "2", features = [] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

`crate-type` 中的 `staticlib` / `cdylib` 是为移动端准备的，桌面端保留 `rlib` 即可工作，但模板通常保留全部。

## 配置归属

| 配置内容 | 位置 |
|---|---|
| 产品名、版本、identifier | `tauri.conf.json` 顶层 |
| 前端开发地址、构建命令、产物目录 | `tauri.conf.json` 的 `build` |
| 窗口初始参数 | `tauri.conf.json` 的 `app.windows` |
| CSP、资源协议 | `tauri.conf.json` 的 `app.security` |
| 安装包格式与签名 | `tauri.conf.json` 的 `bundle` |
| 插件参数 | `tauri.conf.json` 的 `plugins` |
| 权限 | `src-tauri/capabilities/*.json` |
| Rust 依赖与编译选项 | `src-tauri/Cargo.toml` |
| 前端依赖与脚本 | `package.json` |

字段级说明见 `../../docs/config-reference.md`，不要凭记忆写配置字段。

## 常见问题

- **`frontendDist` 写错**：打包后白屏，但 `tauri dev` 正常。检查目录层级（相对 `src-tauri`）。
- **端口不一致**：Vite 自动换端口后 Tauri 仍连旧端口。设置 `strictPort` 或同步修改 `devUrl`。
- **`identifier` 随意修改**：应用数据目录、单实例标识、更新通道都会变化。发布后应保持稳定。
- **在 `src-tauri` 里跑 `pnpm`**：`pnpm tauri` 需要在前端项目根执行；`cargo` 才在 `src-tauri` 执行。
- **把业务逻辑写进 `lib.rs`**：项目变大后难以维护，应按 `tauri-architecture` Skill 分层。

## References

- 配置字段与默认值：`../../docs/config-reference.md`
- 命令与执行目录：`../../docs/command-cheatsheet.md`
- 权限体系：`../tauri-security/SKILL.md`
- 架构分层：`../tauri-architecture/SKILL.md`
