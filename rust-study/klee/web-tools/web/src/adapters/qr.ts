export interface QrTools {
  generateQrSvg(text: string, level: string): string;
  generateQrPngBase64(text: string, level: string, sizePx: number): string;
  decodeQr(bytes: Uint8Array): string[];
}

let toolsPromise: Promise<QrTools> | null = null;

export function loadQrTools(): Promise<QrTools> {
  if (!toolsPromise) {
    toolsPromise = import("../../../dist-wasm/qr/bundler/web_tools_qr_wasm.js").then(
      async (module) => {
        module.init();
        return {
          generateQrSvg: module.generateQrSvg,
          generateQrPngBase64: module.generateQrPngBase64,
          decodeQr: module.decodeQr,
        };
      },
    );
  }
  return toolsPromise;
}

export async function makeQrSvg(
  text: string,
  level: string,
  load: () => Promise<QrTools> = loadQrTools,
): Promise<string> {
  const tools = await load();
  return tools.generateQrSvg(text, level);
}

export async function makeQrPngBase64(
  text: string,
  level: string,
  sizePx: number,
  load: () => Promise<QrTools> = loadQrTools,
): Promise<string> {
  const tools = await load();
  return tools.generateQrPngBase64(text, level, sizePx);
}

export async function decodeQrBytes(
  bytes: Uint8Array,
  load: () => Promise<QrTools> = loadQrTools,
): Promise<string[]> {
  const tools = await load();
  return tools.decodeQr(bytes);
}

export async function decodeQrFile(file: File): Promise<string[]> {
  const bytes = new Uint8Array(await file.arrayBuffer());
  return decodeQrBytes(bytes);
}
