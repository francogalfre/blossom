import { expect, test } from "bun:test";
import { HookSessionTracker, readHookEvent } from "@blossom/adapter";
import { zcode } from "../source/agent.ts";
import { RecordingHost } from "./host.ts";

function hook(eventName: string, fields: object = {}): object {
  return {
    session_id: "session-123",
    transcript_path: "/tmp/zcode-hook/transcript.jsonl",
    cwd: "/workspace/demo",
    permission_mode: "default",
    hook_event_name: eventName,
    agent_type: "main",
    ...fields,
  };
}

function after(payloads: object[]): RecordingHost {
  const host = new RecordingHost();
  const tracker = new HookSessionTracker(
    host,
    zcode,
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
    hook("UserPromptSubmit", { prompt: "Write a sorting function for me" }),
    hook("PreToolUse", {
      tool_name: "Write",
      tool_input: { file_path: "src/index.ts", content: "..." },
      tool_use_id: "tool-123",
    }),
    hook("PostToolUse", {
      tool_name: "Write",
      tool_input: { file_path: "src/index.ts", content: "..." },
      tool_use_id: "tool-123",
      tool_response: {},
    }),
    hook("Stop", { stop_hook_active: false, last_assistant_message: "Done." }),
  ]);

  expect(host.calls).toEqual(["started session-123 zcode", "completed session-123"]);
  expect(host.work).toContain("session-123 titled Write a sorting function for me");
  expect(host.work).toContain('session-123 does "Write index.ts"');
  expect(host.work).toContain("session-123 plans Write index.ts:completed");
});

test("the steps say what each call does, never what it holds, and a failed call fails", () => {
  const host = after([
    hook("UserPromptSubmit", { prompt: "Fix it" }),
    hook("PreToolUse", {
      tool_name: "Write",
      tool_input: { file_path: ".env", content: "secret" },
      tool_use_id: "one",
    }),
    hook("PostToolUseFailure", {
      tool_name: "Write",
      tool_input: { file_path: ".env", content: "secret" },
      tool_use_id: "one",
      error: "denied",
      is_interrupt: false,
    }),
    hook("PreToolUse", { tool_name: "Edit", tool_input: {}, tool_use_id: "two" }),
    hook("Stop"),
  ]);

  expect(host.work.filter((line) => line.includes(" plans ")).at(-1)).toBe(
    "session-123 plans Write .env:failed Editing a file:failed",
  );
  expect(host.work.join("\n")).not.toContain("secret");
});

test("a session stays until its process is gone, since zcode sends no end of a session", () => {
  const host = new RecordingHost();
  let isAlive = true;
  const tracker = new HookSessionTracker(
    host,
    zcode,
    () => isAlive,
    1_000,
    () => () => {},
  );
  const prompt = readHookEvent(hook("UserPromptSubmit", { prompt: "Go" }), 4821);
  if (prompt === undefined) {
    throw new Error("not a hook event");
  }

  tracker.observe(prompt);
  tracker.closeSessionsWhoseProcessIsGone();
  isAlive = false;
  tracker.closeSessionsWhoseProcessIsGone();

  expect(host.calls).toEqual(["started session-123 zcode", "closed session-123"]);
});

test("a payload without its transcript is not one of zcode", () => {
  expect(
    after([{ session_id: "first", cwd: "/project", hook_event_name: "UserPromptSubmit" }]).calls,
  ).toEqual([]);
});
