import { expect, test } from "bun:test";
import { readHookEvent } from "../source/hook/payload.ts";
import { SessionTracker } from "../source/session/tracker.ts";
import { Clock } from "./clock.ts";
import { RecordingHost } from "./host.ts";
import { hook } from "./payload.ts";

function workAfter(payloads: unknown[]): string[] {
  const host = new RecordingHost();
  const tracker = new SessionTracker(host, "claude", () => true, 1_000, new Clock().runAfter);
  for (const payload of payloads) {
    const event = readHookEvent(payload);
    if (event !== undefined) {
      tracker.observe(event);
    }
  }
  return host.work;
}

test("the folder of a session is its context, like its title, once", () => {
  expect(
    workAfter([
      hook("first", "UserPromptSubmit", { cwd: "/Users/someone/projects/blossom" }),
      hook("first", "PreToolUse", {
        cwd: "/Users/someone/projects/blossom/apps",
        tool_name: "Bash",
      }),
      hook("second", "UserPromptSubmit", { cwd: "/projects/left\u202eright" }),
    ]).filter((line) => line.includes(" in ")),
  ).toEqual(["first in blossom", "second in left\\u202eright"]);
});

test("each tool call of the session is a step that ends as it ran", () => {
  const work = workAfter([
    hook("first", "UserPromptSubmit"),
    hook("first", "PreToolUse", { tool_name: "Read", tool_use_id: "one" }),
    hook("first", "PreToolUse", { tool_name: "Read", tool_use_id: "two" }),
    hook("first", "PostToolUse", { tool_name: "Read", tool_use_id: "two" }),
    hook("first", "PreToolUse", { tool_name: "Read", tool_use_id: "three", agent_id: "a1" }),
    hook("first", "PostToolUseFailure", { tool_name: "Read", tool_use_id: "one" }),
    hook("first", "PreToolUse", { tool_name: "Bash", tool_use_id: "four" }),
    hook("first", "PostToolBatch"),
  ]).filter((line) => line.includes(" plans "));

  expect(work).toEqual([
    "first plans Read:in_progress",
    "first plans Read:in_progress Read:in_progress",
    "first plans Read:in_progress Read:completed",
    "first plans Read:failed Read:completed",
    "first plans Read:failed Read:completed Bash:in_progress",
    "first plans Read:failed Read:completed Bash:failed",
  ]);
});

test("a call without an identifier ends the oldest call of its tool that runs", () => {
  const work = workAfter([
    hook("first", "PreToolUse", { tool_name: "Edit" }),
    hook("first", "PreToolUse", { tool_name: "Edit" }),
    hook("first", "PostToolUse", { tool_name: "Edit" }),
  ]).filter((line) => line.includes(" plans "));

  expect(work.at(-1)).toBe("first plans Edit:completed Edit:in_progress");
});

test("a prompt after the turn ended starts the steps again and fifty are kept", () => {
  const calls = Array.from({ length: 60 }, (_, index) =>
    hook("first", "PreToolUse", { tool_name: `Tool${index}`, tool_use_id: `${index}` }),
  );
  const work = workAfter([
    ...calls,
    hook("first", "Stop", { background_tasks: [] }),
    hook("first", "UserPromptSubmit"),
  ]).filter((line) => line.includes(" plans "));
  const longest = work.at(-3)?.split(" ").slice(2) ?? [];

  expect(longest.length).toBe(50);
  expect(longest[0]).toBe("Tool10:in_progress");
  expect(work.at(-1)).toBe("first plans ");
});

test("the prompt a session starts by itself after a subagent keeps the steps of the turn", () => {
  const work = workAfter([
    hook("first", "UserPromptSubmit"),
    hook("first", "PreToolUse", { tool_name: "Agent", tool_use_id: "one" }),
    hook("first", "PostToolUse", { tool_name: "Agent", tool_use_id: "one" }),
    hook("first", "SubagentStart", { agent_id: "a1", agent_type: "general-purpose" }),
    hook("first", "SubagentStop", { agent_id: "a1", agent_type: "general-purpose" }),
    hook("first", "Stop", { background_tasks: [] }),
    hook("first", "UserPromptSubmit"),
    hook("first", "PreToolUse", { tool_name: "Read", tool_use_id: "two" }),
  ]).filter((line) => line.includes(" plans "));

  expect(work.at(-1)).toBe("first plans Agent:completed Read:in_progress");
});

test("a session that goes idle fails the calls that never reported", () => {
  const work = workAfter([
    hook("first", "PreToolUse", { tool_name: "Bash", tool_use_id: "one" }),
    hook("first", "Notification", { notification_type: "idle_prompt" }),
  ]).filter((line) => line.includes(" plans "));

  expect(work.at(-1)).toBe("first plans Bash:failed");
});

test("a call with an identifier ends its own call before an older one of its tool", () => {
  const work = workAfter([
    hook("first", "PreToolUse", { tool_name: "Read" }),
    hook("first", "PreToolUse", { tool_name: "Read", tool_use_id: "two" }),
    hook("first", "PostToolUse", { tool_name: "Read", tool_use_id: "two" }),
  ]).filter((line) => line.includes(" plans "));

  expect(work.at(-1)).toBe("first plans Read:in_progress Read:completed");
});

test("the subagents of a session are counted from their start to their stop", () => {
  const work = workAfter([
    hook("first", "UserPromptSubmit"),
    hook("first", "SubagentStart", { agent_id: "a1", agent_type: "general-purpose" }),
    hook("first", "SubagentStart", { agent_id: "a2", agent_type: "Explore" }),
    hook("first", "SubagentStart", { agent_id: "a3", agent_type: "" }),
    hook("first", "SubagentStop", { agent_id: "a3", agent_type: "" }),
    hook("first", "SubagentStop", { agent_id: "a9", agent_type: "general-purpose" }),
    hook("first", "SubagentStop", { agent_id: "a1", agent_type: "general-purpose" }),
    hook("first", "SubagentStop", { agent_id: "a1", agent_type: "general-purpose" }),
  ]).filter((line) => line.includes(" runs "));

  expect(work).toEqual(["first runs 1", "first runs 2", "first runs 1"]);
});

test("a stop that lists no running subagent forgets the ones that never stopped", () => {
  const runningSubagent = { type: "subagent", status: "running" };
  const work = workAfter([
    hook("first", "SubagentStart", { agent_id: "a1", agent_type: "general-purpose" }),
    hook("first", "SubagentStart", { agent_id: "a2", agent_type: "general-purpose" }),
    hook("first", "Stop", { background_tasks: [runningSubagent] }),
    hook("first", "Stop", { background_tasks: [] }),
  ]).filter((line) => line.includes(" runs "));

  expect(work).toEqual(["first runs 1", "first runs 2", "first runs 0"]);
});

test("a failed turn forgets the subagents and ends the steps that ran", () => {
  const work = workAfter([
    hook("first", "SubagentStart", { agent_id: "a1", agent_type: "general-purpose" }),
    hook("first", "PreToolUse", { tool_name: "Agent", tool_use_id: "one" }),
    hook("first", "StopFailure"),
  ]);

  expect(work.slice(-2)).toEqual(["first plans Agent:failed", "first runs 0"]);
});
