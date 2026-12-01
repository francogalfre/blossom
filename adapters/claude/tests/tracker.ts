import { expect, test } from "bun:test";
import { homedir } from "node:os";
import { readHookEvent } from "../source/hook/payload.ts";
import { SessionTracker } from "../source/session/tracker.ts";
import { RecordingHost } from "./host.ts";
import { hook } from "./payload.ts";

const runningSubagent = {
  id: "a62919d4b020c04a9",
  type: "subagent",
  status: "running",
  description: "Run two commands",
  agent_type: "general-purpose",
};

function callsAfter(payloads: unknown[]): string[] {
  const host = new RecordingHost();
  const tracker = new SessionTracker(host, "claude");
  for (const payload of payloads) {
    const event = readHookEvent(payload);
    if (event !== undefined) {
      tracker.observe(event);
    }
  }
  return host.calls;
}

test("a session is named after the folder it runs in, once", () => {
  const host = new RecordingHost();
  const tracker = new SessionTracker(host, "claude");
  const payloads = [
    hook("first", "UserPromptSubmit", { cwd: "/Users/someone/projects/blossom/" }),
    hook("first", "PreToolUse", { cwd: "/Users/someone/projects/blossom/apps" }),
    hook("second", "UserPromptSubmit", { cwd: undefined }),
    hook("third", "UserPromptSubmit", { cwd: homedir() }),
    hook("fourth", "UserPromptSubmit", { cwd: "/projects/left\u202eright" }),
  ];

  for (const payload of payloads) {
    const event = readHookEvent(payload);
    if (event !== undefined) {
      tracker.observe(event);
    }
  }

  expect(host.titles).toEqual(["first blossom", "fourth left\\u202eright"]);
});

function journalAfter(payloads: unknown[]): string[] {
  const host = new RecordingHost();
  const tracker = new SessionTracker(host, "claude");
  for (const payload of payloads) {
    const event = readHookEvent(payload);
    if (event !== undefined) {
      tracker.observe(event);
    }
  }
  return host.journal;
}

test("the tool in use is the activity of the session, said after its status", () => {
  const journal = journalAfter([
    hook("first", "PreToolUse", { tool_name: "Bash" }),
    hook("first", "PreToolUse", { tool_name: "Read", agent_id: "a62919d4b020c04a9" }),
    hook("first", "PostToolUse", { tool_name: "Read", agent_id: "a62919d4b020c04a9" }),
    hook("first", "PostToolUse", { tool_name: "Bash" }),
    hook("first", "PreToolUse", { tool_name: "Edit" }),
    hook("first", "PostToolUseFailure", { tool_name: "Edit" }),
    hook("first", "Stop", { background_tasks: [] }),
    hook("first", "PreToolUse", { tool_name: "Bash" }),
  ]);

  expect(journal).toEqual([
    'first does "Bash"',
    'first does ""',
    'first does "Edit"',
    'first does ""',
    "completed first",
    "working first",
    'first does "Bash"',
  ]);
});

test("a tool that never ran is withdrawn by the end of its batch or the next prompt", () => {
  const journal = journalAfter([
    hook("first", "UserPromptSubmit", { prompt: "delete the build" }),
    hook("first", "PreToolUse", { tool_name: "Bash" }),
    hook("first", "PostToolBatch"),
    hook("first", "PreToolUse", { tool_name: "Bash" }),
    hook("first", "UserPromptSubmit", { prompt: "never mind" }),
  ]);

  expect(journal).toEqual([
    'first does ""',
    'first does "Bash"',
    'first does ""',
    'first does "Bash"',
    'first does ""',
  ]);
});

test("a session that asks says no tool, and a tool without a name withdraws the one before", () => {
  const journal = journalAfter([
    hook("first", "UserPromptSubmit", { prompt: "plan it" }),
    hook("first", "PreToolUse", { tool_name: "AskUserQuestion" }),
    hook("first", "PreToolUse", { tool_name: "Read" }),
    hook("first", "PreToolUse", { tool_name: 7 }),
  ]);

  expect(journal).toEqual([
    'first does ""',
    "requires_action first",
    "working first",
    'first does "Read"',
    'first does ""',
  ]);
});

test("a session that is not working says no tool of its own thread", () => {
  const journal = journalAfter([
    hook("first", "UserPromptSubmit", { prompt: "plan it" }),
    hook("first", "PreToolUse", { tool_name: "AskUserQuestion", agent_id: "a62919d4b020c04a9" }),
    hook("first", "PreToolUse", { tool_name: "Bash" }),
    hook("first", "PostToolUse", { tool_name: "Bash" }),
  ]);

  expect(journal).toEqual(['first does ""', "requires_action first"]);
});

test("a turn ends completed and the next prompt makes the session work again", () => {
  const calls = callsAfter([
    hook("first", "SessionStart", { source: "startup" }),
    hook("first", "UserPromptSubmit", { prompt: "touch probe.txt" }),
    hook("first", "PreToolUse", { tool_name: "Bash" }),
    hook("first", "PostToolUse", { tool_name: "Bash" }),
    hook("first", "PostToolBatch"),
    hook("first", "Stop", { background_tasks: [] }),
    hook("first", "SessionStart", { source: "compact" }),
    hook("first", "UserPromptSubmit", { prompt: "again" }),
    hook("first", "StopFailure", { error: "rate_limit" }),
    hook("first", "UserPromptSubmit", { prompt: "once more" }),
  ]);

  expect(calls).toEqual([
    "started first claude",
    "completed first",
    "working first",
    "failed first",
    "working first",
  ]);
});

test("a stop with a running background subagent leaves the session working", () => {
  const calls = callsAfter([
    hook("first", "UserPromptSubmit"),
    hook("first", "Stop", { background_tasks: [runningSubagent] }),
    hook("first", "SubagentStop", { agent_type: "general-purpose" }),
    hook("first", "UserPromptSubmit"),
    hook("first", "Stop", { background_tasks: [] }),
  ]);

  expect(calls).toEqual(["started first claude", "completed first"]);
});

test("a subagent adds no session and makes its session work", () => {
  const subagent = { agent_id: "a62919d4b020c04a9", agent_type: "general-purpose" };
  const calls = callsAfter([
    hook("first", "Stop"),
    hook("first", "SubagentStart", subagent),
    hook("first", "PreToolUse", { ...subagent, tool_name: "Bash" }),
    hook("first", "SubagentStop", subagent),
  ]);

  expect(calls).toEqual(["started first claude", "completed first", "working first"]);
});

test("the agent that compacts a session does not make it work", () => {
  const calls = callsAfter([
    hook("first", "Stop"),
    hook("first", "SubagentStop", { agent_id: "ac05c06c8616e9e95", agent_type: "" }),
    hook("first", "SubagentStop", { agent_id: "ac05c06c8616e9e95" }),
  ]);

  expect(calls).toEqual(["started first claude", "completed first"]);
});

test("two sessions stay separate", () => {
  const calls = callsAfter([
    hook("first", "SessionStart"),
    hook("second", "SessionStart"),
    hook("first", "Stop"),
    hook("second", "StopFailure"),
    hook("first", "SessionEnd", { reason: "other" }),
  ]);

  expect(calls).toEqual([
    "started first claude",
    "completed first",
    "started second claude",
    "failed second",
    "closed first",
  ]);
});

test("a session that never announced itself starts with its first event", () => {
  expect(callsAfter([hook("first", "PreToolUse", { tool_name: "Bash" })])).toEqual([
    "started first claude",
  ]);
  expect(callsAfter([hook("first", "Stop")])).toEqual(["started first claude", "completed first"]);
});

test("the end of a session closes it and forgets it", () => {
  const calls = callsAfter([
    hook("unknown", "SessionEnd", { reason: "other" }),
    hook("first", "Stop"),
    hook("first", "SessionEnd", { reason: "clear" }),
    hook("first", "SessionEnd", { reason: "clear" }),
    hook("first", "Stop"),
  ]);

  expect(calls).toEqual([
    "started first claude",
    "completed first",
    "closed first",
    "started first claude",
    "completed first",
  ]);
});

test("a session waits for the user while claude code asks or shows a dialog", () => {
  const calls = callsAfter([
    hook("first", "PreToolUse", { tool_name: "AskUserQuestion" }),
    hook("first", "PostToolUse", { tool_name: "AskUserQuestion" }),
    hook("first", "PreToolUse", { tool_name: "ExitPlanMode" }),
    hook("first", "PostToolUse", { tool_name: "ExitPlanMode" }),
    hook("first", "Notification", { notification_type: "permission_prompt" }),
    hook("first", "PostToolBatch"),
    hook("first", "Notification", { notification_type: "elicitation_dialog" }),
  ]);

  expect(calls).toEqual([
    "started first claude",
    "requires_action first",
    "working first",
    "requires_action first",
    "working first",
    "requires_action first",
    "working first",
    "requires_action first",
  ]);
});

test("an idle prompt completes a session that works or waits and leaves a failed one failed", () => {
  const calls = callsAfter([
    hook("first", "UserPromptSubmit"),
    hook("first", "Notification", { notification_type: "idle_prompt" }),
    hook("first", "Notification", { notification_type: "permission_prompt" }),
    hook("first", "Notification", { notification_type: "idle_prompt" }),
    hook("second", "StopFailure"),
    hook("second", "Notification", { notification_type: "idle_prompt" }),
    hook("second", "Notification", { notification_type: "auth_success" }),
  ]);

  expect(calls).toEqual([
    "started first claude",
    "completed first",
    "requires_action first",
    "completed first",
    "started second claude",
    "failed second",
  ]);
});

test("a question stays open while another thread of the session works", () => {
  const subagent = { agent_id: "a62919d4b020c04a9", agent_type: "general-purpose" };
  const calls = callsAfter([
    hook("first", "PreToolUse", { tool_name: "AskUserQuestion" }),
    hook("first", "SubagentStart", subagent),
    hook("first", "PreToolUse", { ...subagent, tool_name: "Bash" }),
    hook("first", "PostToolUse", { ...subagent, tool_name: "Bash" }),
    hook("first", "PostToolBatch", subagent),
    hook("first", "Notification", { notification_type: "permission_prompt" }),
    hook("first", "SubagentStop", subagent),
    hook("first", "PostToolUse", { tool_name: "AskUserQuestion" }),
    hook("first", "PreToolUse", { ...subagent, tool_name: "ExitPlanMode" }),
    hook("first", "PostToolBatch"),
    hook("first", "Stop", { background_tasks: [runningSubagent] }),
    hook("first", "PostToolUse", { ...subagent, tool_name: "ExitPlanMode" }),
  ]);

  expect(calls).toEqual([
    "started first claude",
    "requires_action first",
    "working first",
    "requires_action first",
    "working first",
  ]);
});

test("a cleared session closes and the next one starts with its first prompt", () => {
  const calls = callsAfter([
    hook("first", "Stop"),
    hook("first", "SessionEnd", { reason: "clear" }),
    hook("second", "SessionStart", { source: "clear" }),
  ]);

  expect(calls).toEqual(["started first claude", "completed first", "closed first"]);

  const prompted = callsAfter([
    hook("second", "SessionStart", { source: "clear" }),
    hook("second", "UserPromptSubmit", { prompt: "again" }),
  ]);

  expect(prompted).toEqual(["started second claude"]);
});

test("unknown events, unknown fields and malformed payloads are tolerated", () => {
  const calls = callsAfter([
    hook("first", "PreModelSwitch", { tool_name: 7, background_tasks: "none", effort: {} }),
    hook("first", "Stop", { background_tasks: [null, "running", { type: "shell" }] }),
    { hook_event_name: "Stop" },
    { session_id: "second" },
    "Stop",
    null,
  ]);

  expect(calls).toEqual(["started first claude", "completed first"]);
});
