import { expect, test } from "bun:test";
import { readHookEvent } from "../source/hook/payload.ts";
import { hookBody } from "./body.ts";

const secret = "the prompt of the user";

test("a body gives its session, the event its hook names, its few fields and the process", () => {
  const body = hookBody("first", "PreToolUse", {
    promptId: "turn-1",
    toolName: "run_terminal_command",
    toolUseId: "call-1",
    toolInput: { command: secret, description: "List the files" },
    toolInputTruncated: false,
    tool_input: { command: secret },
  });

  expect(readHookEvent(body, 4821)).toEqual({
    sessionIdentifier: "first",
    name: "PreToolUse",
    promptIdentifier: "turn-1",
    toolUseIdentifier: "call-1",
    toolName: "run_terminal_command",
    toolLabel: "List the files",
    folder: "/Users/someone/blossom",
    promptTitle: undefined,
    notificationType: undefined,
    subagentIdentifier: undefined,
    isInsideASubagent: false,
    reason: undefined,
    processIdentifier: 4821,
    terminal: undefined,
  });
  expect(JSON.stringify(readHookEvent(body, 4821))).not.toContain(secret);
});

test("the event is the one the hook names, not one the payload carries", () => {
  const body = {
    event: "PostToolUse",
    payload: { sessionId: "first", hook_event_name: "SessionEnd", hookEventName: "session_end" },
  };

  expect(readHookEvent(body, undefined)?.name).toBe("PostToolUse");
});

test("a prompt gives the first line of its text as the title, and nothing else of it", () => {
  const body = hookBody("first", "UserPromptSubmit", {
    prompt: `Fix the flaky notch tests\n${secret}`,
  });

  expect(readHookEvent(body, undefined)?.promptTitle).toBe("Fix the flaky notch tests");
  expect(JSON.stringify(readHookEvent(body, undefined))).not.toContain(secret);
});

test("a notification gives its type, and a stop its reason", () => {
  const notification = hookBody("first", "Notification", {
    notificationType: "permission_prompt",
    message: secret,
    level: "info",
  });
  const stop = hookBody("first", "Stop", {
    reason: "end_turn",
    stopHookActive: false,
    lastAssistantMessage: secret,
  });

  expect(readHookEvent(notification, undefined)?.notificationType).toBe("permission_prompt");
  expect(readHookEvent(stop, undefined)?.reason).toBe("end_turn");
  expect(JSON.stringify(readHookEvent(stop, undefined))).not.toContain(secret);
});

test("a payload with the type of a subagent is inside one, except the start the parent reports", () => {
  const inside = hookBody("child", "PreToolUse", {
    toolName: "read_file",
    toolUseId: "call-1",
    subagentType: "explore",
  });
  const started = hookBody("first", "SubagentStart", {
    subagentId: "child",
    subagentType: "explore",
    description: secret,
  });
  const stopped = hookBody("child", "SubagentStop", {
    phase: "gate",
    subagentId: "child",
    subagentType: "explore",
  });

  expect(readHookEvent(inside, undefined)?.isInsideASubagent).toBe(true);
  expect(readHookEvent(started, undefined)).toMatchObject({
    isInsideASubagent: false,
    subagentIdentifier: "child",
  });
  expect(readHookEvent(stopped, undefined)?.isInsideASubagent).toBe(true);
  expect(JSON.stringify(readHookEvent(started, undefined))).not.toContain(secret);
});

test("a command and a subagent say their description, and a file tool the name of its file", () => {
  const labels = [
    ["run_terminal_command", { command: secret, description: "Run the tests" }],
    ["run_terminal_command", { command: secret }],
    ["spawn_subagent", { prompt: secret, description: "Explore the reducer" }],
    ["read_file", { target_file: "/Users/someone/blossom/crates/reducer.rs" }],
    ["search_replace", { file_path: "notch.swift", old_string: secret, new_string: secret }],
    ["write", { file_path: "/a/plan.md", content: secret }],
    ["read_file", "a truncated input … [truncated]"],
    ["list_dir", { target_directory: "/Users/someone/blossom" }],
    ["hashline_edit", {}],
    ["web_search", { query: secret }],
    ["linear__save_issue", {}],
  ].map(([toolName, toolInput]) =>
    readHookEvent(hookBody("first", "PreToolUse", { toolName, toolInput }), undefined),
  );

  expect(labels.map((event) => event?.toolLabel)).toEqual([
    "Run the tests",
    "Running a command",
    "Explore the reducer",
    "Read reducer.rs",
    "Edit notch.swift",
    "Write plan.md",
    "Reading a file",
    "Listing a folder",
    "Editing a file",
    "Searching the web",
    "Using linear__save_issue",
  ]);
  expect(JSON.stringify(labels)).not.toContain(secret);
});

test("a field that is missing, not a string, empty or too long is no field", () => {
  const body = hookBody("first", "PreToolUse", {
    toolName: ["run_terminal_command"],
    toolUseId: 7,
    promptId: "",
    cwd: "x".repeat(4097),
    notificationType: "",
    subagentType: 7,
    reason: "x".repeat(65),
  });

  expect(readHookEvent(body, undefined)).toMatchObject({
    toolName: undefined,
    toolUseIdentifier: undefined,
    promptIdentifier: undefined,
    folder: undefined,
    notificationType: undefined,
    isInsideASubagent: false,
    reason: undefined,
  });
});

test("a body without a named event, a payload or a session is no event", () => {
  const bodies: unknown[] = [
    null,
    "Stop",
    [],
    { event: "Stop" },
    { payload: { sessionId: "first" } },
    { event: 3, payload: { sessionId: "first" } },
    { event: "Stop", payload: [] },
    { event: "Stop", payload: "first" },
    { event: "Stop", payload: { session_id: "first" } },
    { event: "Stop", payload: { sessionId: 1 } },
    { event: "Stop", payload: { sessionId: "" } },
    { event: "Stop", payload: { sessionId: "a".repeat(129) } },
  ];

  for (const body of bodies) {
    expect(readHookEvent(body, undefined)).toBeUndefined();
  }
  expect(readHookEvent(hookBody("a".repeat(128), "Stop"), undefined)).toBeDefined();
});
