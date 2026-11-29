import { describe, expect, it } from "vitest";
import type { WorkspaceDefinition } from "../types";
import {
  createNewWorkspace,
  fromDraft,
  splitTags,
  toDraft,
} from "./workspaceDraft";

function definition(overrides: Partial<WorkspaceDefinition> = {}): WorkspaceDefinition {
  return {
    id: "demo",
    name: "Demo",
    description: "desc",
    workingDirectory: "C:\\demo",
    terminalTitle: "Demo Title",
    shell: "pwsh",
    commands: [
      {
        type: "Executable",
        fileName: ".\\demo.exe",
        arguments: "--port 8080",
      },
    ],
    environmentVariables: { FOO: "1" },
    enabled: true,
    order: 1,
    tags: ["a", "b"],
    ...overrides,
  };
}

describe("workspaceDraft", () => {
  it("round-trips fields and trims values", () => {
    const draft = toDraft(definition());
    draft.id = " demo ";
    draft.name = " Demo ";
    draft.description = "  desc  ";
    draft.workingDirectory = " C:\\demo ";
    draft.commands[0].fileName = " .\\demo.exe ";
    draft.commands[0].arguments = " --port 8080 ";
    draft.environmentVariables[0].value = "2";

    const result = fromDraft(draft);

    expect(result.id).toBe("demo");
    expect(result.name).toBe("Demo");
    expect(result.description).toBe("desc");
    expect(result.workingDirectory).toBe("C:\\demo");
    expect(result.commands[0].fileName).toBe(".\\demo.exe");
    expect(result.commands[0].arguments).toBe("--port 8080");
    expect(result.environmentVariables).toEqual({ FOO: "2" });
  });

  it("falls back terminal title to name when empty", () => {
    const draft = toDraft(definition({ terminalTitle: "" }));
    draft.name = " 名称 ";
    expect(fromDraft(draft).terminalTitle).toBe("名称");
  });

  it("drops empty optional fields", () => {
    const draft = toDraft(
      definition({
        description: undefined,
        shellArguments: "",
        commands: [{ type: "None" }],
        environmentVariables: {},
      }),
    );

    const result = fromDraft(draft);

    expect(result.description).toBeUndefined();
    expect(result.shellArguments).toBeUndefined();
    expect(result.commands[0].fileName).toBeUndefined();
    expect(result.commands[0].command).toBeUndefined();
  });

  it("dedupes tags case-insensitively", () => {
    expect(splitTags(" a, B, a ,, b ")).toEqual(["a", "B"]);
  });

  it("drops empty and duplicate environment variable keys", () => {
    const draft = toDraft(definition());
    draft.environmentVariables = [
      { uid: 1, key: " A ", value: "1" },
      { uid: 2, key: "a", value: "2" },
      { uid: 3, key: "", value: "x" },
      { uid: 4, key: "B", value: "3" },
    ];

    expect(fromDraft(draft).environmentVariables).toEqual({ A: "1", B: "3" });
  });

  it("creates new workspace matching WPF defaults", () => {
    const config = {
      version: 1,
      terminal: {
        executable: "wt.exe",
        defaultShell: "powershell",
        reuseWindow: true,
        keepOpen: true,
      },
      logLevel: "Information",
      showConsole: false,
      workspaces: [definition({ order: 3 })],
    };

    const created = createNewWorkspace(
      config,
      "C:\\current",
      new Date(2026, 0, 2, 3, 4, 5),
    );

    expect(created.id).toBe("workspace-030405");
    expect(created.name).toBe("新工作区");
    expect(created.terminalTitle).toBe("新工作区");
    expect(created.workingDirectory).toBe("C:\\current");
    expect(created.shell).toBe("powershell");
    expect(created.order).toBe(4);
    expect(created.commands).toEqual([{ type: "None" }]);
  });
});
