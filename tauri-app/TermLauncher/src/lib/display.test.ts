import { describe, expect, it } from "vitest";
import type { ValidationIssue, ValidationReport } from "../types";
import {
  describeValidation,
  displayCommand,
  formatValidationMessage,
} from "./display";

function report(
  isValid: boolean,
  issues: ValidationIssue[] = [],
): ValidationReport {
  return { workspaceId: "demo", issues, isValid };
}

const error = (message: string): ValidationIssue => ({
  severity: "Error",
  code: "W_TEST",
  message,
});

describe("displayCommand", () => {
  it("handles empty and none commands", () => {
    expect(displayCommand([])).toBe("（无命令）");
    expect(displayCommand([{ type: "None" }])).toBe("（无命令）");
  });

  it("renders executable and shell commands", () => {
    expect(
      displayCommand([
        { type: "Executable", fileName: ".\\a.exe", arguments: "--x" },
        { type: "ShellCommand", command: "npm run dev" },
      ]),
    ).toBe("[Executable] .\\a.exe --x && [ShellCommand] npm run dev");
  });
});

describe("describeValidation", () => {
  it("reports pending before validation", () => {
    expect(describeValidation(undefined)).toEqual({
      tone: "pending",
      text: "未校验",
    });
  });

  it("reports pass and warning states", () => {
    expect(describeValidation(report(true))).toEqual({
      tone: "ok",
      text: "通过",
    });
    expect(
      describeValidation(
        report(true, [
          { severity: "Warning", code: "W_X", message: "warn" },
        ]),
      ),
    ).toEqual({ tone: "warn", text: "通过（有警告）" });
  });

  it("limits error text to two messages", () => {
    const status = describeValidation(
      report(false, [error("第一条"), error("第二条"), error("第三条")]),
    );

    expect(status.tone).toBe("error");
    expect(status.text).toBe("未通过：第一条；第二条");
  });
});

describe("formatValidationMessage", () => {
  it("formats pass, warning and errors", () => {
    expect(formatValidationMessage(report(true))).toBe("校验通过。");
    expect(
      formatValidationMessage(
        report(true, [{ severity: "Warning", code: "W", message: "w" }]),
      ),
    ).toBe("校验通过。（存在警告）");
    expect(formatValidationMessage(report(false, [error("bad")]))).toBe(
      "校验未通过：bad",
    );
  });
});
