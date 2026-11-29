import { describe, expect, it } from "vitest";
import { cloneData } from "./clone";

describe("cloneData", () => {
  it("deep clones nested structures", () => {
    const source = {
      id: "a",
      commands: [{ type: "None" }],
      environmentVariables: { A: "1" },
      optional: undefined,
    };

    const copy = cloneData(source);
    copy.commands[0].type = "Script";
    copy.environmentVariables.A = "2";

    expect(source.commands[0].type).toBe("None");
    expect(source.environmentVariables.A).toBe("1");
    expect("optional" in copy).toBe(false);
  });
});
