import { expect, test } from "bun:test";
import { titleOfToolCall } from "../source/hook/title.ts";
import { labelOfToolCall } from "../source/session/label.ts";

test("a file tool names its file, and without one says what it does", () => {
  expect(labelOfToolCall("read_file", { path: "/Users/someone/blossom/notes.md" })).toBe(
    "Read notes.md",
  );
  expect(labelOfToolCall("fs_write", { path: "source/main.ts", content: "x" })).toBe(
    "Write main.ts",
  );
  expect(labelOfToolCall("fs_append", { path: "log.txt" })).toBe("Write log.txt");
  expect(labelOfToolCall("str_replace", { path: "tracker.ts" })).toBe("Edit tracker.ts");
  expect(labelOfToolCall("delete_file", { path: "old.ts" })).toBe("Delete old.ts");
  expect(labelOfToolCall("read_file", {})).toBe("Reading a file");
  expect(labelOfToolCall("fs_write", { path: 7 })).toBe("Writing a file");
  expect(labelOfToolCall("str_replace", undefined)).toBe("Editing a file");
  expect(labelOfToolCall("delete_file", "old.ts")).toBe("Deleting a file");
});

test("every tool of kiro reads in plain words", () => {
  const labels = [
    ["execute_bash", "Running a command"],
    ["execute_pwsh", "Running a command"],
    ["list_directory", "Listing a folder"],
    ["file_search", "Finding files"],
    ["grep_search", "Searching the code"],
    ["code", "Searching the code"],
    ["remote_web_search", "Searching the web"],
    ["web_fetch", "Fetching a page"],
    ["invoke_sub_agent", "Running a subagent"],
    ["introspect", "Reading the documentation"],
    ["knowledge", "Searching the knowledge base"],
  ];

  expect(labels.map(([toolName]) => [toolName, labelOfToolCall(toolName ?? "", {})])).toEqual(
    labels,
  );
});

test("a tool of a server names its server, and a tool kiro does not document its name", () => {
  expect(labelOfToolCall("mcp_postgres_query", { sql: "select 1" })).toBe("Using postgres");
  expect(labelOfToolCall("mcp_", {})).toBe("Using a tool");
  expect(labelOfToolCall("disclose_context", {})).toBe("Using disclose_context");
});

test("a permission names the command, the subject or the whole input of its call", () => {
  expect(titleOfToolCall("execute_bash", { command: "rm -rf build" })).toBe("rm -rf build");
  expect(titleOfToolCall("execute_bash", { command: "npm test", working_dir: "/tmp" })).toBe(
    '{"working_dir":"/tmp"} npm test',
  );
  expect(titleOfToolCall("read_file", { path: "/home/user/notes/todo.md" })).toBe(
    "read_file /home/user/notes/todo.md",
  );
  expect(titleOfToolCall("web_fetch", { url: "https://kiro.dev", mode: "full" })).toBe(
    "web_fetch https://kiro.dev",
  );
  expect(titleOfToolCall("mcp_postgres_query", { sql: "SELECT 1;", path: "x" })).toBe(
    'mcp_postgres_query {"sql":"SELECT 1;","path":"x"}',
  );
  expect(titleOfToolCall("execute_bash", { cmd: "ls" })).toBe('execute_bash {"cmd":"ls"}');
  expect(titleOfToolCall("introspect", {})).toBe("introspect");
  expect(titleOfToolCall("execute_bash", { command: "echo \u001b[2Jhidden\nnext" })).toBe(
    "echo \\u001b[2Jhidden\\nnext",
  );
});
