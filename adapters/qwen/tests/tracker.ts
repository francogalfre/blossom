import { expect, test } from "bun:test";
import { HookSessionTracker, readHookEvent } from "@blossom/adapter";
import { qwenCode } from "../source/agent.ts";
import { RecordingHost } from "./host.ts";

function hook(eventName: string, fields: object = {}): object {
  return {
    session_id: "first",
    transcript_path: "/Users/someone/.qwen/projects/-project/chats/first.jsonl",
    cwd: "/project",
    hook_event_name: eventName,
    timestamp: "2026-12-02T23:38:02.000Z",
    permission_mode: "default",
    ...fields,
  };
}

function after(payloads: object[]): RecordingHost {
  const host = new RecordingHost();
  const tracker = new HookSessionTracker(
    host,
    qwenCode,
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
      tool_name: "run_shell_command",
      tool_input: { command: "npm test", is_background: false, description: "Run the tests" },
      tool_use_id: "call_1",
    }),
    hook("PostToolUse", {
      tool_name: "run_shell_command",
      tool_input: { command: "npm test", is_background: false, description: "Run the tests" },
      tool_use_id: "call_1",
      tool_response: {},
    }),
    hook("PostToolBatch"),
    hook("Stop", { stop_hook_active: false, last_assistant_message: "Done." }),
    hook("SessionEnd", { reason: "prompt_input_exit" }),
  ]);

  expect(host.calls).toEqual(["started first qwen", "completed first", "closed first"]);
  expect(host.work).toContain("first titled Write a sorting function for me");
  expect(host.work).toContain('first does "Run the tests"');
  expect(host.work).toContain("first plans Run the tests:completed");
});

test("the steps say what each call does with the names of qwen code, never what it holds", () => {
  const host = after([
    hook("UserPromptSubmit", { prompt: "Fix it" }),
    hook("PreToolUse", {
      tool_name: "write_file",
      tool_input: { file_path: "/project/notes.md", content: "secret" },
      tool_use_id: "one",
    }),
    hook("PostToolUse", {
      tool_name: "write_file",
      tool_input: { file_path: "/project/notes.md", content: "secret" },
      tool_use_id: "one",
    }),
    hook("PreToolUse", {
      tool_name: "read_file",
      tool_input: { file_path: "/a/b.ts" },
      tool_use_id: "two",
    }),
    hook("PostToolUseFailure", {
      tool_name: "read_file",
      tool_input: { file_path: "/a/b.ts" },
      tool_use_id: "two",
      error: "not found",
    }),
    hook("PreToolUse", {
      tool_name: "grep_search",
      tool_input: { pattern: "secret" },
      tool_use_id: "three",
    }),
    hook("PreToolUse", { tool_name: "todo_write", tool_input: { todos: [] }, tool_use_id: "four" }),
    hook("PreToolUse", {
      tool_name: "mcp__linear__save_issue",
      tool_input: {},
      tool_use_id: "five",
    }),
    hook("PostToolBatch"),
  ]);

  expect(host.work.filter((line) => line.includes(" plans ")).at(-1)).toBe(
    "first plans Write notes.md:completed Read b.ts:failed Searching the code:failed Updating the plan:failed Using linear:failed",
  );
  expect(host.work.join("\n")).not.toContain("secret");
});

test("subagents are counted from their start to their stop, and their calls are not steps", () => {
  const host = after([
    hook("UserPromptSubmit", { prompt: "Look around" }),
    hook("SubagentStart", { agent_id: "agent-1", agent_type: "Explorer" }),
    hook("PreToolUse", { tool_name: "glob", tool_input: { pattern: "*" }, agent_id: "agent-1" }),
    hook("SubagentStop", { agent_id: "agent-1", agent_type: "Explorer", stop_hook_active: false }),
  ]);

  expect(host.work.filter((line) => line.includes(" runs "))).toEqual([
    "first runs 1",
    "first runs 0",
  ]);
  expect(host.work.some((line) => line.includes(" plans "))).toBe(false);
});

test("a question, a plan and a permission prompt need you, and idle is done", () => {
  for (const waiting of [
    hook("PreToolUse", { tool_name: "ask_user_question", tool_input: { questions: [] } }),
    hook("PreToolUse", { tool_name: "exit_plan_mode", tool_input: { plan: "# Plan" } }),
    hook("Notification", {
      notification_type: "permission_prompt",
      message: "Qwen Code needs your permission to use run_shell_command",
    }),
  ]) {
    const host = after([hook("UserPromptSubmit", { prompt: "Go" }), waiting]);

    expect(host.calls).toEqual(["started first qwen", "requires_action first"]);
  }
  expect(
    after([
      hook("UserPromptSubmit", { prompt: "Go" }),
      hook("Notification", { notification_type: "idle_prompt" }),
    ]).calls,
  ).toEqual(["started first qwen", "completed first"]);
});

test("a failed turn fails, without the process that reported it", () => {
  const host = new RecordingHost();
  const tracker = new HookSessionTracker(
    host,
    qwenCode,
    (process) => process === 4821,
    1_000,
    () => () => {},
  );
  for (const [payload, process] of [
    [hook("UserPromptSubmit", { prompt: "Go" }), 4821],
    [hook("StopFailure", { error: "rate_limit" }), undefined],
  ] as const) {
    const event = readHookEvent(payload, process);
    if (event !== undefined) {
      tracker.observe(event);
    }
  }
  tracker.closeSessionsWhoseProcessIsGone();

  expect(host.calls).toEqual(["started first qwen", "failed first"]);
});
