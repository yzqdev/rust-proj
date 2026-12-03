export interface JsonConverter {
  jsonToToml(input: string): string;
  jsonToTomlCompatible(input: string): string;
}

let converterPromise: Promise<JsonConverter> | null = null;

export function loadJsonConverter(): Promise<JsonConverter> {
  if (!converterPromise) {
    converterPromise = import("../../../dist-wasm/json/bundler/web_tools_json_wasm.js").then(
      async (module) => {
        module.init();
        return {
          jsonToToml: module.jsonToToml,
          jsonToTomlCompatible: module.jsonToTomlCompatible,
        };
      },
    );
  }
  return converterPromise;
}

export async function convertJson(
  input: string,
  compatible: boolean,
  load: () => Promise<JsonConverter> = loadJsonConverter,
): Promise<string> {
  const converter = await load();
  return compatible ? converter.jsonToTomlCompatible(input) : converter.jsonToToml(input);
}
