import { expect, test } from "bun:test";
import { homedir } from "node:os";
import { readHookEvent } from "../source/hook/payload.ts";
import { SessionTracker } from "../source/session/tracker.ts";
import { Clock } from "./clock.ts";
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
  const tracker = new SessionTracker(host, "claude", () => true, 1_000, new Clock().runAfter);
  for (const payload of payloads) {
    const event = readHookEvent(payload);
    if (event !== undefined) {
      tracker.observe(event);
    }
  }
  return host.calls;
}

test("a session is named after its first prompt and its folder, and a subagent moves nothing", () => {
  const host = new RecordingHost();
  const tracker = new SessionTracker(host, "claude", () => true, 1_000, new Clock().runAfter);
  const payloads = [
    hook("first", "UserPromptSubmit", {
      cwd: "/Users/someone/projects/blossom/",
      prompt: "Fix the flaky notch tests\nand then the rest",
    }),
    hook("first", "PreToolUse", { cwd: "/Users/someone/projects/blossom/apps" }),
    hook("first", "PreToolUse", { cwd: "/Users/someone/elsewhere", agent_id: "a1" }),
    hook("first", "UserPromptSubmit", { prompt: "Now the countdown" }),
    hook("second", "UserPromptSubmit", { cwd: undefined, prompt: "/clear" }),
    hook("third", "UserPromptSubmit", { cwd: homedir() }),
    hook("fourth", "UserPromptSubmit", { cwd: "/projects/left\u202eright" }),
    hook("fifth", "PreToolUse", { cwd: "/projects/late" }),
    hook("fifth", "UserPromptSubmit", { prompt: "Say \u202ewhat it is about" }),
  ];

  for (const payload of payloads) {
    const event = readHookEvent(payload);
    if (event !== undefined) {
      tracker.observe(event);
    }
  }

  expect(host.titles).toEqual([
    "first Fix the flaky notch tests undefined blossom",
    "fourth left\\u202eright undefined undefined",
    "fifth late undefined undefined",
    "fifth Say what it is about undefined late",
  ]);
});

function journalAfter(payloads: unknown[]): string[] {
  const host = new RecordingHost();
  const tracker = new SessionTracker(host, "claude", () => true, 1_000, new Clock().runAfter);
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
    'first does "Running a command"',
    'first does ""',
    'first does "Editing a file"',
    'first does ""',
    "completed first",
    "working first",
    'first does "Running a command"',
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
    'first does "Running a command"',
    'first does ""',
    'first does "Running a command"',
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
    'first does "Reading a file"',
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
    hook("first", "UserPromptSubmit"),
    hook("second", "UserPromptSubmit"),
    hook("first", "Stop"),
    hook("second", "StopFailure"),
    hook("first", "SessionEnd", { reason: "other" }),
  ]);

  expect(calls).toEqual([
    "started first claude",
    "started second claude",
    "completed first",
    "failed second",
    "closed first",
  ]);
});

test("a session starts with the first event that gives it a status", () => {
  const subagent = { agent_id: "a62919d4b020c04a9", agent_type: "general-purpose" };
  const started = ["started first claude"];
  const startedAndWaiting = [...started, "requires_action first"];

  for (const payload of [
    hook("first", "UserPromptSubmit"),
    hook("first", "PreToolUse", { tool_name: "Bash" }),
    hook("first", "PostToolUse", { tool_name: "Bash" }),
    hook("first", "PostToolUseFailure", { tool_name: "Bash" }),
    hook("first", "PostToolBatch"),
    hook("first", "SubagentStart", subagent),
    hook("first", "SubagentStop", subagent),
    hook("first", "Stop", { background_tasks: [runningSubagent] }),
  ]) {
    expect(callsAfter([payload])).toEqual(started);
  }
  expect(callsAfter([hook("first", "Stop")])).toEqual([...started, "completed first"]);
  expect(callsAfter([hook("first", "StopFailure")])).toEqual([...started, "failed first"]);
  expect(callsAfter([hook("first", "PreToolUse", { tool_name: "AskUserQuestion" })])).toEqual(
    startedAndWaiting,
  );
  for (const notificationType of ["permission_prompt", "elicitation_dialog"]) {
    expect(
      callsAfter([hook("first", "Notification", { notification_type: notificationType })]),
    ).toEqual(startedAndWaiting);
  }
});

test("a session that opens shows nothing until an event gives it a status", () => {
  const calls = callsAfter([
    hook("first", "SessionStart", { source: "startup" }),
    hook("first", "SessionStart", { source: "resume" }),
    hook("first", "Notification", { notification_type: "idle_prompt" }),
    hook("first", "Notification", { notification_type: "auth_success" }),
    hook("first", "Notification"),
    hook("first", "SubagentStart", { agent_id: "ac05c06c8616e9e95", agent_type: "" }),
    hook("first", "SubagentStop", { agent_id: "ac05c06c8616e9e95" }),
    hook("first", "PreModelSwitch"),
    hook("first", "SessionEnd", { reason: "other" }),
    hook("second", "SessionStart", { source: "startup" }),
    hook("second", "UserPromptSubmit"),
  ]);

  expect(calls).toEqual(["started second claude"]);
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
  const cleared = [
    hook("first", "Stop"),
    hook("first", "SessionEnd", { reason: "clear" }),
    hook("second", "SessionStart", { source: "clear" }),
  ];
  const callsUntilCleared = ["started first claude", "completed first", "closed first"];

  expect(callsAfter(cleared)).toEqual(callsUntilCleared);
  expect(callsAfter([...cleared, hook("second", "UserPromptSubmit")])).toEqual([
    ...callsUntilCleared,
    "started second claude",
  ]);
});

test("a session cleared while it works closes without a completion", () => {
  expect(
    callsAfter([
      hook("first", "UserPromptSubmit"),
      hook("first", "PreToolUse", { tool_name: "Bash" }),
      hook("first", "SessionEnd", { reason: "clear" }),
      hook("second", "SessionStart", { source: "clear" }),
    ]),
  ).toEqual(["started first claude", "closed first"]);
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

test("the events cursor-agent posts through the hooks of claude code start and change nothing", () => {
  const cursorEvents = [
    "sessionStart",
    "beforeSubmitPrompt",
    "preToolUse",
    "postToolUse",
    "postToolUseFailure",
    "subagentStart",
    "subagentStop",
    "preCompact",
    "stop",
    "sessionEnd",
  ];
  const ofCursor = (sessionIdentifier: string) =>
    cursorEvents.map((eventName) => ({
      conversation_id: sessionIdentifier,
      generation_id: "generation",
      model: "default",
      session_id: sessionIdentifier,
      hook_event_name: eventName,
      cursor_version: "2026.03.30",
      workspace_roots: ["/project"],
      user_email: "someone@example.com",
      transcript_path: null,
      prompt: "say hello",
      tool_name: "Shell",
      tool_input: { command: "echo hello" },
      status: "completed",
    }));

  expect(callsAfter(ofCursor("first"))).toEqual([]);
  expect(callsAfter([hook("second", "UserPromptSubmit"), ...ofCursor("second")])).toEqual(
    callsAfter([hook("second", "UserPromptSubmit")]),
  );
});

function withoutATranscript(sessionIdentifier: string): unknown[] {
  return [
    {
      hook_event_name: "UserPromptSubmit",
      session_id: sessionIdentifier,
      prompt_id: "prompt",
      prompt: "say hello",
    },
    {
      hook_event_name: "PreToolUse",
      session_id: sessionIdentifier,
      cwd: "/project",
      workspace_roots: ["/project"],
      tool_name: "RunCommand",
      tool_input: { command: "echo hello" },
    },
    {
      hookEventName: "stop",
      hook_event_name: "Stop",
      sessionId: sessionIdentifier,
      cwd: "/project",
      workspaceRoot: "/project",
    },
    hook(sessionIdentifier, "Stop", { transcript_path: undefined }),
    hook(sessionIdentifier, "StopFailure", { transcript_path: null }),
    hook(sessionIdentifier, "SessionEnd", { transcript_path: 42 }),
  ];
}

test("a payload without the transcript claude code always sends starts and changes nothing", () => {
  expect(callsAfter(withoutATranscript("first"))).toEqual([]);
  expect(callsAfter([hook("second", "UserPromptSubmit"), ...withoutATranscript("second")])).toEqual(
    callsAfter([hook("second", "UserPromptSubmit")]),
  );
});
