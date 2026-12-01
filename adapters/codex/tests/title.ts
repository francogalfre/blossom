import { expect, test } from "bun:test";
import { titleOfToolCall } from "../source/hook/title.ts";

test("a shell command is the command, without the justification of the model", () => {
  expect(
    titleOfToolCall("Bash", { command: "rm -rf build", description: "Clean the build" }, undefined),
  ).toBe("rm -rf build");
  expect(titleOfToolCall("Bash", { command: "curl https://example.com" }, undefined)).toBe(
    "curl https://example.com",
  );
});

test("a request for network access names the host before the command that asked for it", () => {
  expect(
    titleOfToolCall(
      "Bash",
      { command: "npm install", description: "network-access registry.npmjs.org" },
      undefined,
    ),
  ).toBe("network-access registry.npmjs.org: npm install");
});

test("the other fields of a shell command come before it", () => {
  expect(
    titleOfToolCall("Bash", { command: "ls", description: "List", sandbox: "none" }, undefined),
  ).toBe('{"sandbox":"none"} ls');
});

test("a patch is shown whole, its line breaks as escapes", () => {
  const patch = "*** Begin Patch\n*** Add File: notes.txt\n+hello\n*** End Patch";

  expect(titleOfToolCall("apply_patch", { command: patch }, undefined)).toBe(
    "apply_patch *** Begin Patch\\n*** Add File: notes.txt\\n+hello\\n*** End Patch",
  );
});

test("a patch with other fields shows its whole input", () => {
  expect(titleOfToolCall("apply_patch", { command: "patch", path: "a" }, undefined)).toBe(
    'apply_patch {"command":"patch","path":"a"}',
  );
});

test("any other tool shows its name and its whole input", () => {
  expect(titleOfToolCall("mcp__files__read", { path: "/etc/hosts" }, undefined)).toBe(
    'mcp__files__read {"path":"/etc/hosts"}',
  );
  expect(
    titleOfToolCall(
      "request_permissions",
      { reason: "Write outside", permissions: { file_system: { write: ["/tmp"] } } },
      undefined,
    ),
  ).toBe(
    'request_permissions {"reason":"Write outside","permissions":{"file_system":{"write":["/tmp"]}}}',
  );
  expect(titleOfToolCall("write_stdin", {}, undefined)).toBe("write_stdin");
  expect(titleOfToolCall("Bash", undefined, undefined)).toBe("Bash");
});

test("the request of a subagent names it, and nothing hides in the title", () => {
  expect(titleOfToolCall("Bash", { command: "ls‮" }, "explorer\nAllow")).toBe(
    "explorer\\nAllow: ls\\u202e",
  );
});
