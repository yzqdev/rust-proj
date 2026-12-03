import { describe, expect, it } from "vitest";
import { decodeQrBytes, makeQrPngBase64, makeQrSvg, type QrTools } from "../src/adapters/qr";

const tools: QrTools = {
  generateQrSvg(text, _level) {
    if (!text) throw new Error("QR encoding failed");
    return `<svg data-text="${text}"></svg>`;
  },
  generateQrPngBase64(text, _level, sizePx) {
    if (!text) throw new Error("QR encoding failed");
    return `png:${text}:${sizePx}`;
  },
  decodeQr(bytes) {
    const marker = new TextEncoder().encode("qr-content:");
    const content = findSubsequence(bytes, marker);
    if (!content) throw new Error("no QR code found in image");
    return [new TextDecoder().decode(content)];
  },
};

function findSubsequence(haystack: Uint8Array, needle: Uint8Array): Uint8Array | null {
  const index = haystack.findIndex((_, i) =>
    needle.every((byte, j) => haystack[i + j] === byte),
  );
  if (index < 0) return null;
  return haystack.slice(index + needle.length);
}

function loadTestTools(): Promise<QrTools> {
  return Promise.resolve(tools);
}

describe("QR adapter", () => {
  it("generates an SVG through the WASM API", async () => {
    expect(await makeQrSvg("hello", "M", loadTestTools)).toBe('<svg data-text="hello"></svg>');
  });

  it("generates PNG base64 through the WASM API", async () => {
    expect(await makeQrPngBase64("hello", "H", 240, loadTestTools)).toBe("png:hello:240");
  });

  it("surfaces generation errors", async () => {
    await expect(makeQrPngBase64("", "M", 240, loadTestTools)).rejects.toThrow("QR encoding failed");
  });

  it("decodes image bytes into QR texts", async () => {
    const bytes = new TextEncoder().encode("prefix qr-content:https://example.com");
    expect(await decodeQrBytes(bytes, loadTestTools)).toEqual(["https://example.com"]);
  });
});
