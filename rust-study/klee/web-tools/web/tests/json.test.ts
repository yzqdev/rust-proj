import { describe, expect, it } from "vitest";
import { convertJson, type JsonConverter } from "../src/adapters/json";

const converter: JsonConverter = {
  jsonToToml(input) {
    if (input.includes("null")) {
      throw new Error("TOML has no null type");
    }
    return `ok:${input.length}`;
  },
  jsonToTomlCompatible(input) {
    return `compatible:${input.length}`;
  },
};

function loadTestConverter(): Promise<JsonConverter> {
  return Promise.resolve(converter);
}

describe("JSON adapter", () => {
  it("calls strict conversion through the WASM API", async () => {
    expect(await convertJson('{"a":1}', false, loadTestConverter)).toBe("ok:7");
  });

  it("calls compatible conversion through the WASM API", async () => {
    expect(await convertJson('{"a":null}', true, loadTestConverter)).toBe("compatible:10");
  });

  it("surfaces conversion errors", async () => {
    await expect(convertJson('{"a":null}', false, loadTestConverter)).rejects.toThrow(
      "TOML has no null type",
    );
  });
});
