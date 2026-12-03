import { expect, test } from "bun:test";
import { HookSessionTracker, readHookEvent } from "@blossom/adapter";
import { codebuddyCode } from "../source/agent.ts";
import { RecordingHost } from "./host.ts";

function hook(eventName: string, fields: object = {}): object {
  return {
    session_id: "abc123",
    transcript_path: "/Users/someone/.codebuddy/projects/demo/00893aaf.jsonl",
    cwd: "/Users/someone/demo",
    permission_mode: "default",
    hook_event_name: eventName,
    ...fields,
  };
}

function after(payloads: object[]): RecordingHost {
  const host = new RecordingHost();
  const tracker = new HookSessionTracker(
    host,
    codebuddyCode,
    () => true,
    1_000,
    () => () => {},
  );
  for (const payload of payloads) {
    const event = readHookEvent(payload, 4821);
    if (event !== undefined) {
      tracker.observe(event);
    }
  }
  return host;
}

test("a prompt starts a session titled after it, and its turn ends done", () => {
  const host = after([
    hook("UserPromptSubmit", {
      generation_id: "a1b2c3d4",
      prompt: "Write a function to calculate the factorial of a number",
    }),
    hook("PreToolUse", {
      tool_name: "Write",
      tool_input: { file_path: "/path/to/file.txt", content: "file content" },
    }),
    hook("PostToolUse", {
      tool_name: "Write",
      tool_input: { file_path: "/path/to/file.txt", content: "file content" },
      tool_response: { filePath: "/path/to/file.txt", success: true },
    }),
    hook("Stop", { stop_hook_active: false }),
    hook("SessionEnd", { reason: "other" }),
  ]);

  expect(host.calls).toEqual(["started abc123 codebuddy", "completed abc123", "closed abc123"]);
  expect(host.work).toContain(
    "abc123 titled Write a function to calculate the factorial of a number",
  );
  expect(host.work).toContain('abc123 does "Write file.txt"');
  expect(host.work).toContain("abc123 plans Write file.txt:completed");
});

test("the steps say what each call does, never what it holds, and a failed call or turn fails", () => {
  const host = after([
    hook("UserPromptSubmit", { prompt: "Fix it" }),
    hook("PreToolUse", { tool_name: "Bash", tool_input: { command: "npm test secret" } }),
    hook("PostToolUseFailure", { tool_name: "Bash", tool_input: { command: "npm test secret" } }),
    hook("PreToolUse", { tool_name: "Task", tool_input: {} }),
    hook("StopFailure"),
  ]);

  expect(host.work.filter((line) => line.includes(" plans ")).at(-1)).toBe(
    "abc123 plans Running a command:failed Running a subagent:failed",
  );
  expect(host.calls.at(-1)).toBe("failed abc123");
  expect(host.work.join("\n")).not.toContain("secret");
});

test("a permission prompt needs you until the next event, and idle is done", () => {
  const host = after([
    hook("UserPromptSubmit", { prompt: "Go" }),
    hook("PreToolUse", { tool_name: "Bash", tool_input: { command: "ls" } }),
    hook("Notification", {
      message: "WorkBuddy Code needs your permission to use Bash",
      notification_type: "permission_prompt",
    }),
    hook("PostToolUse", { tool_name: "Bash", tool_input: { command: "ls" } }),
    hook("Notification", { notification_type: "idle_prompt" }),
  ]);

  expect(host.calls).toEqual([
    "started abc123 codebuddy",
    "requires_action abc123",
    "working abc123",
    "completed abc123",
  ]);
  expect(host.raised).toEqual([]);
});
