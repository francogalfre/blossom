import { expect, test } from "bun:test";
import { labelOfToolCall } from "@blossom/adapter";
import { toolsOfClaudeCode } from "../source/hook/tools.ts";

test("a command is said by its description and never by its text", () => {
  expect(
    labelOfToolCall(toolsOfClaudeCode, "Bash", {
      command: "rm -rf build",
      description: "Remove the old build",
    }),
  ).toBe("Remove the old build");
  expect(
    labelOfToolCall(toolsOfClaudeCode, "Bash", { command: "curl -H 'token: secret' example.com" }),
  ).toBe("Running a command");
  expect(labelOfToolCall(toolsOfClaudeCode, "Bash", { command: "ls", description: " \n\t" })).toBe(
    "Running a command",
  );
  expect(labelOfToolCall(toolsOfClaudeCode, "Bash", "rm -rf build")).toBe("Running a command");
});

test("a file is said by its verb and its name, without its folder or its content", () => {
  expect(
    labelOfToolCall(toolsOfClaudeCode, "Edit", {
      file_path: "/Users/someone/blossom/crates/application/src/reducer.rs",
      old_string: "secret",
      new_string: "other",
    }),
  ).toBe("Edit reducer.rs");
  expect(
    labelOfToolCall(toolsOfClaudeCode, "Read", {
      file_path: "/Users/someone/blossom/package.json",
    }),
  ).toBe("Read package.json");
  expect(
    labelOfToolCall(toolsOfClaudeCode, "Write", { file_path: "notes.md", content: "secret" }),
  ).toBe("Write notes.md");
  expect(
    labelOfToolCall(toolsOfClaudeCode, "MultiEdit", { file_path: "/a/b/c.ts", edits: [] }),
  ).toBe("Edit c.ts");
  expect(
    labelOfToolCall(toolsOfClaudeCode, "NotebookEdit", { notebook_path: "/a/study.ipynb" }),
  ).toBe("Edit study.ipynb");
  expect(labelOfToolCall(toolsOfClaudeCode, "Read", { file_path: 7 })).toBe("Reading a file");
  expect(labelOfToolCall(toolsOfClaudeCode, "Write", { file_path: "/" })).toBe("Writing a file");
});

test("a search, a page, a subagent and the tools of the agent read as words", () => {
  expect(labelOfToolCall(toolsOfClaudeCode, "Grep", { pattern: "password" })).toBe(
    "Searching the code",
  );
  expect(labelOfToolCall(toolsOfClaudeCode, "Glob", { pattern: "**/*.env" })).toBe("Finding files");
  expect(
    labelOfToolCall(toolsOfClaudeCode, "WebFetch", { url: "https://example.com/private" }),
  ).toBe("Fetching a page");
  expect(labelOfToolCall(toolsOfClaudeCode, "WebSearch", { query: "a secret" })).toBe(
    "Searching the web",
  );
  expect(
    labelOfToolCall(toolsOfClaudeCode, "Agent", {
      description: "Review the reducer",
      prompt: "the whole task",
    }),
  ).toBe("Review the reducer");
  expect(labelOfToolCall(toolsOfClaudeCode, "Task", { prompt: "the whole task" })).toBe(
    "Running a subagent",
  );
  expect(labelOfToolCall(toolsOfClaudeCode, "Yield", {})).toBe("Waiting for background work");
  expect(labelOfToolCall(toolsOfClaudeCode, "ToolSearch", { query: "select:Read" })).toBe(
    "Loading tools",
  );
  expect(labelOfToolCall(toolsOfClaudeCode, "mcp__linear__save_issue", { title: "a secret" })).toBe(
    "Using linear",
  );
  expect(labelOfToolCall(toolsOfClaudeCode, "mcp__", {})).toBe("Using a tool");
  expect(labelOfToolCall(toolsOfClaudeCode, "LSP", { file: "a.ts" })).toBe("Using LSP");
});

test("what the agent writes is cleaned and cut before it is shown", () => {
  expect(
    labelOfToolCall(toolsOfClaudeCode, "Bash", {
      command: "true",
      description: "Run\u0000 the \u202etests\u200b\nof the\r\nadapter\u001b[31m",
    }),
  ).toBe("Run the tests of the adapter [31m");
  expect(
    labelOfToolCall(toolsOfClaudeCode, "Bash", {
      command: "true",
      description:
        "Run every test of every adapter one after another so nothing is left out of it at all",
    }),
  ).toBe("Run every test of every adapter one after another so nothing is left out of it…");
  expect(
    labelOfToolCall(toolsOfClaudeCode, "Read", { file_path: `/a/${"b".repeat(500)}.ts` }),
  ).toBe(`Read ${"b".repeat(59)}…`);
  expect(labelOfToolCall(toolsOfClaudeCode, "Read", { file_path: "/a/\u202egnp.exe" })).toBe(
    "Read gnp.exe",
  );
  expect(labelOfToolCall(toolsOfClaudeCode, `Tool${"x".repeat(300)}`, {})).toBe(
    `Using Tool${"x".repeat(35)}…`,
  );
});
