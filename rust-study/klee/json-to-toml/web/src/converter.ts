export interface Converter {
  jsonToToml(input: string): string;
  jsonToTomlCompatible(input: string): string;
}

let converterPromise: Promise<Converter> | null = null;

export function loadConverter(): Promise<Converter> {
  if (!converterPromise) {
    converterPromise = import("../../dist-wasm/bundler/json_to_toml_wasm.js").then(async (module) => {
      module.init();
      return {
        jsonToToml: module.jsonToToml,
        jsonToTomlCompatible: module.jsonToTomlCompatible,
      };
    });
  }
  return converterPromise;
}

export async function convertJson(
  input: string,
  compatible: boolean,
  load: () => Promise<Converter> = loadConverter,
): Promise<string> {
  const converter = await load();
  return compatible ? converter.jsonToTomlCompatible(input) : converter.jsonToToml(input);
}
