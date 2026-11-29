# JSON → TOML 转换工具

这是 `F:\rust-proj\rust-study\klee` workspace 下的功能子项目。Cargo workspace 根在 `klee/`，三个 Rust crate 位于根 workspace 的 `crates/`：

- `../crates/json-to-toml-core`：共享核心转换库；Rust API / CLI / WASM 共用同一实现。
- `../crates/json-to-toml-cli`：命令行工具 `json2toml`。
- `../crates/json-to-toml-wasm`：`wasm-bindgen` 适配层。
- `web`：pnpm + Vue 3 + Vite 8 + Element Plus + Tailwind CSS 4 + SCSS 浏览器示例，调用 WASM，纯前端转换。

## 环境

- Rust 1.100.0 stable / Cargo 1.100.0（本机实测）。
- `wasm32-unknown-unknown` target。
- `wasm-pack 0.15.1`（本机安装）。
- Node 26.13.0 / pnpm 12.18.0；前端示例使用 pnpm。

## Rust API

```rust
use json_to_toml_core::{json_to_toml, json_to_toml_with_mode, value_to_toml, ConvertMode};

let toml = json_to_toml(r#"{"name":"示例","enabled":true}"#)?;
let toml = value_to_toml(&serde_json::json!({"name":"示例"}))?;
let toml = json_to_toml_with_mode(r#"{"a":null}"#, ConvertMode::Compatible)?;
```

核心 API：
- `json_to_toml(&str) -> Result<String, ConvertError>`
- `json_to_toml_with_mode(&str, ConvertMode) -> Result<String, ConvertError>`
- `value_to_toml(&serde_json::Value) -> Result<String, ConvertError>`
- `value_to_toml_with_mode(&serde_json::Value, ConvertMode) -> Result<String, ConvertError>`
- `json_file_to_toml_file(input, output) -> Result<(), FileConvertError>`
- `json_file_to_toml_file_with_mode(input, output, mode)`

## CLI

```powershell
cd F:\rust-proj\rust-study\klee
cargo test --workspace
cargo build -p json2toml --release
$cli = "F:\deps\cargo-target\release\json2toml.exe"   # 本机 CARGO_TARGET_DIR 实测值
& $cli json-to-toml/examples/sample.json
& $cli json-to-toml/examples/sample.json -o output.toml
Get-Content json-to-toml/examples/sample.json -Raw | & $cli
& $cli json-to-toml/examples/sample.json --stdout
& $cli --help
& $cli --version
```

参数：
- `input`：输入 JSON 文件；省略或 `-` 时读取 stdin。
- `-o, --output`：输出文件。
- `--stdout`：输出到 stdout。
- `--mode strict|compatible`：转换模式，默认 strict。
- `--strict`：等价于 `--mode strict`。
- `--compatible`：跳过 `null`，可能丢失数据。
- `-q, --quiet`：减少非必要输出。
- `--force`：覆盖已有输出文件。
- `-h, --help`、`-V, --version`。

错误写入 stderr；转换结果写入 stdout 或目标文件。默认不覆盖已有文件。

## WASM

构建命令（生成到独立发布目录，不污染源码目录）：

```powershell
cd F:\rust-proj\rust-study\klee
wasm-pack build crates/json-to-toml-wasm --target web --release --out-dir F:\rust-proj\rust-study\klee\json-to-toml\dist-wasm\web
wasm-pack build crates/json-to-toml-wasm --target bundler --release --out-dir F:\rust-proj\rust-study\klee\json-to-toml\dist-wasm\bundler
```

`--out-dir` 使用绝对路径；相对路径会被 wasm-pack 按 crate 目录解析。

浏览器 ES module（`web` 目标）：

```javascript
import init, { jsonToToml, jsonToTomlCompatible } from "./dist-wasm/web/json_to_toml_wasm.js";

await init();
const toml = jsonToToml('{"name":"示例"}');
// 兼容模式跳过 null（可能丢失数据）
const loose = jsonToTomlCompatible('{"a":1,"b":null}');
```

Vite / bundler 目标：

```javascript
import { init, jsonToToml } from "./dist-wasm/bundler/json_to_toml_wasm.js";

init();
const toml = jsonToToml('{"name":"示例"}');
```

注意：
- `--target bundler` 的生成模块导出显式 `init()`，不是 `default()`。
- `--target web` 同时导出默认 `__wbg_init()` 和显式 `init()`；默认 `await init()` 用于加载 wasm，模块内的 `init()` 仅初始化 panic hook。

## 前端示例

技术栈：pnpm + Vue 3 + Vite 8 + Element Plus + Tailwind CSS 4 + SCSS。

```powershell
cd web
pnpm install --no-frozen-lockfile
pnpm test
pnpm run build
pnpm run dev
```

首次安装若 pnpm 12 提示 `ERR_PNPM_IGNORED_BUILDS`，`pnpm-workspace.yaml` 已配置 `allowBuilds` 放行 `esbuild` 和 `@parcel/watcher`，无需再手工审批。`pnpm run build` 包含 `vue-tsc --noEmit`。

`web/src/converter.ts` 从 `dist-wasm/bundler/json_to_toml_wasm.js` 加载转换函数。Vue SFC 在 `web/src/App.vue`，UI 使用 Element Plus 组件与 Tailwind 4 工具类，局部/全局样式使用 SCSS。示例提供 JSON 输入、TOML 输出、转换、复制、清空、示例 JSON、兼容模式和错误提示。转换在浏览器本地执行，不上传数据。

Vite 需要 `vite-plugin-wasm` 处理 `.wasm` 导入；生产构建已验证，产物在 `web/dist/`。

## 兼容性

默认严格模式：
- JSON 顶层必须是对象。
- `null` 无 TOML 对应类型，拒绝转换并给出路径。
- 超出 `i64` 的整数拒绝。
- 空键和含控制字符的键拒绝。
- 生成结果会经过 `toml::Value` 再解析校验。

兼容模式：
- 跳过 `null` 对象项和数组项。
- 数据会丢失，需在调用方明确知情时使用。

其他：
- Unicode、中文、转义字符、布尔、整数、有限浮点数均支持。
- 空对象输出为空表；空数组输出 `[]`。
- 对象数组输出 `[[table]]`；数组中混入对象时输出内联表。

## 错误

`ConvertError`：
- `InvalidJson(String)`
- `Incompatible { path, kind }`
- `Render(String)`

`IncompatibleKind` 包括 `Null`、`InvalidKey`、`IntegerOutOfRange`、`NonFiniteNumber`、`TopLevelNotObject`。WASM 侧将错误转为可读 `JsValue` 字符串。

## 已知限制

- 顶层 JSON 数组不支持。
- CLI 一次处理一个输入文件。
- 已验证 `web` 和 `bundler`；未提供 `nodejs` 构建。
- WASM 发布由 wasm-pack 调用 `wasm-opt`；Cargo release profile 使用 opt-level = z、LTO、codegen-units = 1。
- 前端生产构建有 JS chunk > 500 kB 提示（Element Plus 全量注册）；功能不受影响，可后续按需引入优化。
