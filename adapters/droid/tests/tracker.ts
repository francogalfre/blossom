import { expect, test } from "bun:test";
import { HookSessionTracker, readHookEvent } from "@blossom/adapter";
import { droid } from "../source/agent.ts";
import { RecordingHost } from "./host.ts";

function hook(eventName: string, fields: object = {}): object {
  return {
    session_id: "abc123",
    transcript_path: "/Users/someone/.factory/projects/demo/session.jsonl",
    cwd: "/Users/me/project",
    permission_mode: "off",
    hook_event_name: eventName,
    ...fields,
  };
}

function after(payloads: object[]): RecordingHost {
  const host = new RecordingHost();
  const tracker = new HookSessionTracker(
    host,
    droid,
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

test("a prompt starts a session titled after it, its steps name the tools of droid, and its turn ends done", () => {
  const host = after([
    hook("UserPromptSubmit", { prompt: "Add a readme", has_images: false }),
    hook("PreToolUse", {
      tool_name: "Create",
      tool_input: { file_path: "/Users/me/project/file.txt", content: "file content" },
    }),
    hook("PostToolUse", {
      tool_name: "Create",
      tool_input: { file_path: "/Users/me/project/file.txt", content: "file content" },
      tool_response: {},
    }),
    hook("PreToolUse", { tool_name: "Execute", tool_input: { command: "ls secret" } }),
    hook("Stop", { stop_hook_active: false, tool_execution_count: 2, elapsed_time: 1200 }),
    hook("SessionEnd", { reason: "prompt_input_exit" }),
  ]);

  expect(host.calls).toEqual(["started abc123 droid", "completed abc123", "closed abc123"]);
  expect(host.work).toContain("abc123 titled Add a readme");
  expect(host.work.filter((line) => line.includes(" plans ")).at(-1)).toBe(
    "abc123 plans Create file.txt:completed Running a command:failed",
  );
  expect(host.work.join("\n")).not.toContain("secret");
});

test("a permission prompt and an elicitation need you, and a turn the user stops is done", () => {
  for (const notificationType of ["permission_prompt", "elicitation_dialog"]) {
    const host = after([
      hook("UserPromptSubmit", { prompt: "Go" }),
      hook("Notification", { message: "Droid needs you", notification_type: notificationType }),
    ]);

    expect(host.calls).toEqual(["started abc123 droid", "requires_action abc123"]);
  }
  expect(
    after([
      hook("UserPromptSubmit", { prompt: "Go" }),
      hook("PreToolUse", { tool_name: "Execute", tool_input: { command: "sleep 60" } }),
      hook("Notification", { notification_type: "idle_prompt" }),
    ]).work.at(-1),
  ).toBe("abc123 plans Running a command:failed");
});
