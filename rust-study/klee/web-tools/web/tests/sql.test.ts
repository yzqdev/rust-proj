import { describe, expect, it } from "vitest";
import { formatQuery, validateQuery, type SqlTools } from "../src/adapters/sql";

const tools: SqlTools = {
  formatSql(input, _dialect, _indent, uppercase) {
    if (input.includes("selec ")) {
      throw new Error("SQL syntax error at Line: 1, Column: 1");
    }
    return uppercase ? `SELECT\n  ${input.trim()}` : input;
  },
  validateSql(input, _dialect) {
    if (input.includes("selec ")) {
      throw new Error("SQL syntax error at Line: 1, Column: 1");
    }
    return input.split(";").filter((part) => part.trim().length > 0).length;
  },
};

function loadTestTools(): Promise<SqlTools> {
  return Promise.resolve(tools);
}

describe("SQL adapter", () => {
  it("formats SQL through the WASM API", async () => {
    expect(await formatQuery("select 1", "generic", 2, true, loadTestTools)).toBe(
      "SELECT\n  select 1",
    );
  });

  it("returns the statement count from validation", async () => {
    expect(await validateQuery("select 1; select 2", "generic", loadTestTools)).toBe(2);
  });

  it("surfaces syntax errors with position info", async () => {
    await expect(validateQuery("selec *", "generic", loadTestTools)).rejects.toThrow(
      "SQL syntax error at Line: 1, Column: 1",
    );
  });
});
