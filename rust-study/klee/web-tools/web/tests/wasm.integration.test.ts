import { readFile } from "node:fs/promises";
import { beforeAll, describe, expect, it } from "vitest";
// 集成测试：在 Node 中直接加载三个 web 目标的真实 wasm 产物
// （vite-plugin-wasm 的 helper 不支持 Node，故绕过 adapter，用 data URL 显式初始化）。
// 注意：default 导出是 wasm-bindgen 的模块加载器 __wbg_init；
// 各 crate 自己的 init() 仅安装 panic hook，不加载 wasm。
import jsonInit, {
  jsonToToml,
  jsonToTomlCompatible,
} from "../../dist-wasm/json/web/web_tools_json_wasm.js";
import sqlInit, { formatSql, validateSql } from "../../dist-wasm/sql/web/web_tools_sql_wasm.js";
import qrInit, {
  decodeQr,
  generateQrPngBase64,
  generateQrSvg,
} from "../../dist-wasm/qr/web/web_tools_qr_wasm.js";

async function initDataUrl(crateDir: string, wasmFile: string): Promise<string> {
  const wasm = await readFile(new URL(`../../dist-wasm/${crateDir}/web/${wasmFile}`, import.meta.url));
  return `data:application/wasm;base64,${wasm.toString("base64")}`;
}

beforeAll(async () => {
  await jsonInit(await initDataUrl("json", "web_tools_json_wasm_bg.wasm"));
  await sqlInit(await initDataUrl("sql", "web_tools_sql_wasm_bg.wasm"));
  await qrInit(await initDataUrl("qr", "web_tools_qr_wasm_bg.wasm"));
});

describe("real WASM modules (web target)", () => {
  it("JSON → TOML converts and rejects null in strict mode", () => {
    const toml = jsonToToml('{"a":1}');
    expect(toml).toContain('"a" = 1');
    expect(() => jsonToToml('{"a":null}')).toThrow();
    expect(jsonToTomlCompatible('{"a":null}')).not.toContain("null");
  });

  it("SQL format and validate work", () => {
    expect(formatSql("select 1", "generic", 2, true).startsWith("SELECT")).toBe(true);
    expect(validateSql("select 1; select 2", "mysql")).toBe(2);
    expect(() => validateSql("selec * from t", "generic")).toThrow(/Line/);
  });

  it("QR generate/decode roundtrip works", () => {
    expect(generateQrSvg("https://example.com", "M")).toContain("<svg");
    const b64 = generateQrPngBase64("web-tools-integration", "H", 240);
    const bytes = Uint8Array.from(atob(b64), (ch) => ch.charCodeAt(0));
    expect(decodeQr(bytes)).toEqual(["web-tools-integration"]);
  });
});
