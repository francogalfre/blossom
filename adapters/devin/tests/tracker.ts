import { expect, test } from "bun:test";
import { HookSessionTracker, readHookEvent } from "@blossom/adapter";
import { devinCli } from "../source/agent.ts";
import { dialectOfDevin } from "../source/dialect.ts";
import { RecordingHost } from "./host.ts";

const project = "/Users/someone/project";

function hook(eventName: string, fields: object = {}): object {
  return {
    hook_event_name: eventName,
    session_id: "3f8d1c2a",
    prompt_id: "b71e9d40",
    ...fields,
  };
}

function after(payloads: object[]): RecordingHost {
  const host = new RecordingHost();
  const tracker = new HookSessionTracker(
    host,
    devinCli,
    () => true,
    1_000,
    () => () => {},
  );
  for (const payload of payloads) {
    const event = readHookEvent(payload, 4821, undefined, project, dialectOfDevin);
    if (event !== undefined) {
      tracker.observe(event);
    }
  }
  return host;
}

test("a prompt starts a session titled after it, in the folder devin names, and its turn ends done", () => {
  const host = after([
    hook("UserPromptSubmit", { prompt: "Write a sorting function for me" }),
    hook("PreToolUse", { tool_name: "exec", tool_input: { command: "ls", shell_id: "main" } }),
    hook("PostToolUse", {
      tool_name: "exec",
      tool_input: { command: "ls", shell_id: "main" },
      tool_response: { success: true, output: "a\n", error: null },
    }),
    hook("Stop", { stop_hook_active: false }),
    hook("SessionEnd", { reason: "exit" }),
  ]);

  expect(host.calls).toEqual(["started 3f8d1c2a devin", "completed 3f8d1c2a", "closed 3f8d1c2a"]);
  expect(host.work).toContain("3f8d1c2a titled Write a sorting function for me");
  expect(host.work).toContain('3f8d1c2a does "Running a command"');
  expect(host.work).toContain("3f8d1c2a plans Running a command:completed");
});

test("a call whose response did not succeed fails, and the steps never hold what the call holds", () => {
  const host = after([
    hook("UserPromptSubmit", { prompt: "Fix it" }),
    hook("PreToolUse", { tool_name: "edit", tool_input: { secret: "value" } }),
    hook("PostToolUse", {
      tool_name: "edit",
      tool_input: { secret: "value" },
      tool_response: { success: false, output: "", error: "no match" },
    }),
    hook("PreToolUse", { tool_name: "mcp__github__create_issue", tool_input: {} }),
    hook("Stop"),
  ]);

  expect(host.work.filter((line) => line.includes(" plans ")).at(-1)).toBe(
    "3f8d1c2a plans Editing a file:failed Using github:failed",
  );
  expect(host.work.join("\n")).not.toContain("value");
});

test("a question and a plan need you until the next event", () => {
  for (const toolName of ["ask_user_question", "exit_plan_mode"]) {
    const host = after([
      hook("UserPromptSubmit", { prompt: "Go" }),
      hook("PreToolUse", { tool_name: toolName, tool_input: {} }),
    ]);

    expect(host.calls).toEqual(["started 3f8d1c2a devin", "requires_action 3f8d1c2a"]);
  }
});
