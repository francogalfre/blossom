import { expect, test } from "bun:test";
import { HookSessionTracker, readHookEvent } from "@blossom/adapter";
import { qoderCli } from "../source/agent.ts";
import { RecordingHost } from "./host.ts";

function hook(eventName: string, fields: object = {}): object {
  return {
    session_id: "first",
    transcript_path: "/Users/someone/.qoder/projects/blossom/first.jsonl",
    cwd: "/project",
    hook_event_name: eventName,
    permission_mode: "default",
    ...fields,
  };
}

function after(payloads: object[]): RecordingHost {
  const host = new RecordingHost();
  const tracker = new HookSessionTracker(
    host,
    qoderCli,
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
      tool_name: "Bash",
      tool_input: { command: "rm -rf /tmp/build" },
      tool_use_id: "toolu_01ABC123",
    }),
    hook("PostToolUse", {
      tool_name: "Bash",
      tool_input: { command: "rm -rf /tmp/build" },
      tool_use_id: "toolu_01ABC123",
    }),
    hook("Stop", { stop_hook_active: false, last_assistant_message: "Done." }),
    hook("SessionEnd", { reason: "prompt_input_exit" }),
  ]);

  expect(host.calls).toEqual(["started first qoder", "completed first", "closed first"]);
  expect(host.work).toContain("first titled Write a sorting function for me");
  expect(host.work).toContain('first does "Running a command"');
  expect(host.work).toContain("first plans Running a command:completed");
});

test("the steps say what each call does, never what it holds, and a failed call fails", () => {
  const host = after([
    hook("UserPromptSubmit", { prompt: "Fix it" }),
    hook("PreToolUse", {
      tool_name: "Write",
      tool_input: { file_path: "/path/to/file.ts", content: "secret" },
      tool_use_id: "one",
    }),
    hook("PostToolUse", {
      tool_name: "Write",
      tool_input: { file_path: "/path/to/file.ts", content: "secret" },
      tool_response: { success: true, bytes_written: 1024 },
      tool_use_id: "one",
    }),
    hook("PreToolUse", {
      tool_name: "Bash",
      tool_input: { command: "npm test" },
      tool_use_id: "two",
    }),
    hook("PostToolUseFailure", {
      tool_name: "Bash",
      tool_input: { command: "npm test" },
      tool_use_id: "two",
      error: "Command exited with non-zero status code 1",
      error_type: "execution_failed",
      is_interrupt: false,
    }),
    hook("PreToolUse", {
      tool_name: "mcp__github__create_issue",
      tool_input: {},
      tool_use_id: "three",
    }),
    hook("Stop"),
  ]);

  expect(host.work.filter((line) => line.includes(" plans ")).at(-1)).toBe(
    "first plans Write file.ts:completed Running a command:failed Using github:failed",
  );
  expect(host.work.join("\n")).not.toContain("secret");
});

test("subagents are counted from their start to their stop", () => {
  const host = after([
    hook("UserPromptSubmit", { prompt: "Look around" }),
    hook("SubagentStart", { agent_id: "a1b2c3d4", agent_type: "task" }),
    hook("PreToolUse", { tool_name: "Read", tool_input: {}, agent_id: "a1b2c3d4" }),
    hook("SubagentStop", { agent_id: "a1b2c3d4", agent_type: "task", stop_hook_active: false }),
  ]);

  expect(host.work.filter((line) => line.includes(" runs "))).toEqual([
    "first runs 1",
    "first runs 0",
  ]);
  expect(host.work.some((line) => line.includes(" plans "))).toBe(false);
});

test("a question, a plan, a permission prompt and an elicitation need you, and idle is done", () => {
  for (const waiting of [
    hook("PreToolUse", { tool_name: "AskUserQuestion", tool_input: { questions: [] } }),
    hook("PreToolUse", { tool_name: "ExitPlanMode", tool_input: {} }),
    hook("Notification", { notification_type: "permission_prompt" }),
    hook("Notification", { notification_type: "elicitation_dialog" }),
  ]) {
    const host = after([hook("UserPromptSubmit", { prompt: "Go" }), waiting]);

    expect(host.calls).toEqual(["started first qoder", "requires_action first"]);
  }
  expect(
    after([
      hook("UserPromptSubmit", { prompt: "Go" }),
      hook("Notification", { notification_type: "idle_prompt" }),
    ]).calls,
  ).toEqual(["started first qoder", "completed first"]);
});

test("a failed turn fails, and a payload without a transcript is not one of qoder cli", () => {
  expect(
    after([
      hook("UserPromptSubmit", { prompt: "Go" }),
      hook("StopFailure", { error_type: "rate_limit", error: "slow down" }),
    ]).calls,
  ).toEqual(["started first qoder", "failed first"]);
  expect(
    after([{ session_id: "first", cwd: "/project", hook_event_name: "UserPromptSubmit" }]).calls,
  ).toEqual([]);
});
