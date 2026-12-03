# web-tools

Rust WASM 工具箱：把 **前端 JS 做不了或做不好** 的能力打包成 WASM，在浏览器本地运行（无服务端、无上传）。包含三个工具：

| 工具 | 能力 | 为什么需要 WASM |
|---|---|---|
| JSON → TOML | 严格/兼容双模式转换 | 完整 serde_json + toml 语义，错误信息精确 |
| SQL 格式化 / 校验 | 5 方言解析、带行列位置的语法错误、排版 | 多方言完整词法/语法解析器无成熟纯 JS 实现 |
| 二维码生成 / 识别 | SVG/PNG 生成；图片自动定位并解码多个二维码 | 浏览器端 QR 识别基本没有成熟实现，本地解码不上传图片 |

## 结构

```text
web-tools/
├── README.md
├── examples/
│   └── sample.json
├── dist-wasm/
│   ├── json/{web,bundler}/     # web_tools_json_wasm 产物
│   ├── sql/{web,bundler}/      # web_tools_sql_wasm 产物
│   └── qr/{web,bundler}/       # web_tools_qr_wasm 产物
└── web/                        # Vite + Vue 3 + Element Plus + Tailwind 4 + SCSS 单页应用（三个工具标签页）
```

Rust crate（位于 klee 根 workspace 的 `crates/`，统一 `web-tools-*` 前缀）：

| crate | 内容 |
|---|---|
| `web-tools-json-core` | JSON → TOML 转换核心（serde_json + toml，结构化错误） |
| `web-tools-json-wasm` | 导出 `init` / `jsonToToml` / `jsonToTomlCompatible` |
| `web-tools-json-cli` | CLI 二进制 `json2toml`（文件/stdin → stdout/文件，`--mode`） |
| `web-tools-sql-core` | sqlparser 0.64 校验 + sqlformat 0.5 排版，五方言 |
| `web-tools-sql-wasm` | 导出 `init` / `formatSql` / `validateSql` |
| `web-tools-qr-core` | qrcode 0.15 生成 + rqrr 0.11 识别 + image 0.25 解码 |
| `web-tools-qr-wasm` | 导出 `init` / `generateQrSvg` / `generateQrPngBase64` / `decodeQr` |

## WASM API 一览（bundler 产物）

```ts
// dist-wasm/json/bundler/web_tools_json_wasm.js
init(): void;
jsonToToml(input: string): string;                    // 严格模式，null 报错
jsonToTomlCompatible(input: string): string;          // 兼容模式，跳过 null

// dist-wasm/sql/bundler/web_tools_sql_wasm.js
formatSql(input: string, dialect: string, indent_spaces: number, uppercase_keywords: boolean): string;
validateSql(input: string, dialect: string): number;  // 返回语句数量
// dialect: generic/ansi/mysql/postgresql/sqlite；语法错误抛异常，含行列位置

// dist-wasm/qr/bundler/web_tools_qr_wasm.js
generateQrSvg(text: string, level: string): string;           // level: L/M/Q/H
generateQrPngBase64(text: string, level: string, size_px: number): string;
decodeQr(bytes: Uint8Array): string[];                        // 支持图中多个二维码
```

## 构建与运行

```pwsh
# Rust 测试（klee 根执行）
cargo test --workspace

# WASM 产物（三组 × web/bundler）
wasm-pack build crates/web-tools-json-wasm --target web     --release --out-dir web-tools/dist-wasm/json/web
wasm-pack build crates/web-tools-json-wasm --target bundler --release --out-dir web-tools/dist-wasm/json/bundler
wasm-pack build crates/web-tools-sql-wasm --target web     --release --out-dir web-tools/dist-wasm/sql/web
wasm-pack build crates/web-tools-sql-wasm --target bundler --release --out-dir web-tools/dist-wasm/sql/bundler
wasm-pack build crates/web-tools-qr-wasm  --target web     --release --out-dir web-tools/dist-wasm/qr/web
wasm-pack build crates/web-tools-qr-wasm  --target bundler --release --out-dir web-tools/dist-wasm/qr/bundler

# CLI
cargo build -p web-tools-json-cli --release    # 产物 json2toml.exe

# 统一前端演示
cd web-tools/web
pnpm install --no-frozen-lockfile
pnpm test        # adapter 测试 + 真实 wasm 集成测试（三个模块全部加载）
pnpm run build   # vue-tsc + vite build
pnpm dev         # http://localhost:5174
```

## 前端结构

技术栈（按 `vue3-project-init` skill 规范）：Vue 3 + vue-router + Element Plus（unplugin 按需自动导入）+ Tailwind CSS 4 + SCSS + @vueuse/core + axios。

```text
web/web/src/
├── api/            # axios 封装：base.ts（httpService + rawRequest）、types.ts（BaseResponse<T>）
├── adapters/       # wasm 产物懒加载包装（json/sql/qr）
├── assets/         # main.css（@import "tailwindcss"）+ main.scss（自定义样式）
├── components/
│   └── AppSidebar.vue   # 左侧菜单，选中态由 Router 驱动（:default-active="route.path"）
├── router/index.ts # 路由集中定义（hash 模式；/ /json /sql /qr）
└── views/          # JsonTomlTool.vue / SqlTool.vue / QrTool.vue（reactive + toRefs 管理状态）
```

- `vite.config.ts`：`vue` + `vite-plugin-vue-devtools` + `tailwindcss` + `wasm` + `AutoImport`/`Components`（`ElementPlusResolver` 按需自动导入），`@` 别名指向 `src`。
- Element Plus 组件与 `ElMessage` 由 unplugin 自动导入（含样式），无需全量注册；首次构建前先跑一次 `npx vite build` 生成 `auto-imports.d.ts` / `components.d.ts` 供 vue-tsc 使用。
- 通用能力优先 VueUse：剪贴板复制用 `useClipboard`。
- 页面状态收拢为单个 `reactive` state + `toRefs`；视图具备 Loading（`v-loading`）/ Error（`ElMessage.error` / `el-alert`）/ Empty（`el-empty`）状态。
- 本项目为纯本地 WASM 工具，无后端 HTTP API；`src/api/` 仅按规范预置 axios 封装（`httpService` 带 BaseResponse 拦截器、`rawRequest` 空白实例），供后续接入服务端时使用。
- `tests/*.test.ts`：mock adapter 测试 + `wasm.integration.test.ts`（Node 中直接加载 web 目标产物 + data URL 初始化）。

## 已知行为

- vite-plugin-wasm 3.6.0 的 helper 不支持 vitest/Node；集成测试直接用 web 目标产物 + `init("data:application/wasm;base64,...")`，详见 `web/tests/wasm.integration.test.ts`。
- sqlformat 0.5 的 `lines_between_queries: 1` 未产生空行（详见根 known-issues）。
- QR 识别按灰度处理，深色背景浅色二维码等非常规配色可能失败。
- adapter 位于 `src/adapters/` 子目录，相对 wasm 路径为 `../../../dist-wasm/...`（三层），组件化调整目录时注意同步。
