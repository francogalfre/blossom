import { expect, test } from "bun:test";
import { labelOfTool } from "../source/session/tool.ts";

test("a common tool of any agent reads as what it does", () => {
  expect(labelOfTool("Shell")).toBe("Running a command");
  expect(labelOfTool("bash")).toBe("Running a command");
  expect(labelOfTool("run_terminal_cmd")).toBe("Running a command");
  expect(labelOfTool("read_file")).toBe("Reading a file");
  expect(labelOfTool("str_replace")).toBe("Editing a file");
  expect(labelOfTool("apply_patch")).toBe("Editing a file");
  expect(labelOfTool("Write")).toBe("Writing a file");
  expect(labelOfTool("Grep")).toBe("Searching the code");
  expect(labelOfTool("webfetch")).toBe("Fetching a page");
  expect(labelOfTool("Task")).toBe("Running a subagent");
  expect(labelOfTool("todowrite")).toBe("Updating the plan");
});

test("a tool of a server reads as its server, and another tool by its name", () => {
  expect(labelOfTool("mcp__linear__save_issue")).toBe("Using linear");
  expect(labelOfTool("MCP:github")).toBe("Using github");
  expect(labelOfTool("mcp__")).toBe("Using a tool");
  expect(labelOfTool("LSP")).toBe("Using LSP");
  expect(labelOfTool("a\u202eb\nc")).toBe("Using ab c");
  expect(labelOfTool(" ")).toBe("Using a tool");
  expect(labelOfTool(`Tool${"x".repeat(300)}`)).toBe(`Using Tool${"x".repeat(35)}…`);
});
