import { expect, test } from "bun:test";
import { readHookEvent } from "../source/hook/payload.ts";
import { hookBody } from "./body.ts";

const secret = "the prompt of the user";

test("a body gives its session, the event hermes names, its few fields and the process", () => {
  const body = hookBody(
    "20261202_101500_ab12cd",
    "pre_tool_call",
    { task_id: "task-1", tool_call_id: "call-1", turn_id: "turn-1" },
    { name: "terminal", input: { command: secret } },
  );

  expect(readHookEvent(body, 4821)).toEqual({
    sessionIdentifier: "20261202_101500_ab12cd",
    name: "pre_tool_call",
    toolCallIdentifier: "call-1",
    toolName: "terminal",
    toolLabel: "Running a command",
    hasToolFailed: false,
    promptTitle: undefined,
    inputKind: undefined,
    hasTurnFailed: false,
    childSession: undefined,
    processIdentifier: 4821,
  });
  expect(JSON.stringify(readHookEvent(body, 4821))).not.toContain(secret);
});

test("a body without an event or a session, which hermes leaves empty when it does not know it, is nothing", () => {
  const bodies = [
    {},
    { hook_event_name: "pre_llm_call" },
    hookBody("", "on_human_input_request", { kind: "approval" }),
    hookBody("x".repeat(129), "pre_llm_call"),
    { ...hookBody("first", "pre_llm_call"), session_id: null },
    null,
    "pre_llm_call",
  ];

  for (const body of bodies) {
    expect(readHookEvent(body, undefined)).toBeUndefined();
  }
});

test("the message of a turn titles the session with its first line, and nothing else of the turn is kept", () => {
  const body = hookBody("first", "pre_llm_call", {
    user_message: `Fix the flaky notch tests\n${secret}`,
    conversation_history: [{ role: "user", content: secret }],
    is_first_turn: true,
    model: "anthropic/claude-sonnet-4.6",
    platform: "cli",
  });
  const parts = hookBody("first", "pre_llm_call", {
    user_message: [
      { type: "text", text: "Rename " },
      { type: "image_url", image_url: { url: secret } },
      { type: "text", text: `the panel\n${secret}` },
    ],
  });
  const elsewhere = hookBody("first", "post_llm_call", { user_message: "Not a title" });
  const commandToTheAgent = hookBody("first", "pre_llm_call", { user_message: "/compress" });

  expect(readHookEvent(body, undefined)?.promptTitle).toBe("Fix the flaky notch tests");
  expect(readHookEvent(parts, undefined)?.promptTitle).toBe("Rename the panel");
  expect(readHookEvent(elsewhere, undefined)?.promptTitle).toBeUndefined();
  expect(readHookEvent(commandToTheAgent, undefined)?.promptTitle).toBeUndefined();
  for (const read of [body, parts]) {
    expect(JSON.stringify(readHookEvent(read, undefined))).not.toContain(secret);
  }
});

test("a prompt to a person gives its kind and nothing of what it asks", () => {
  const body = hookBody("first", "on_human_input_request", {
    kind: "approval",
    request_id: "a1b2",
    session_key: "cli:first",
    platform: "cli",
    prompt: secret,
  });

  expect(readHookEvent(body, undefined)?.inputKind).toBe("approval");
  expect(JSON.stringify(readHookEvent(body, undefined))).not.toContain(secret);
});

test("the end of a turn says whether it failed, and a subagent names its own session", () => {
  const failed = hookBody("first", "on_session_end", {
    completed: false,
    failed: true,
    interrupted: false,
    turn_exit_reason: secret,
  });
  const interrupted = hookBody("first", "on_session_end", {
    completed: false,
    interrupted: true,
  });
  const started = hookBody("first", "subagent_start", {
    parent_turn_id: "turn-1",
    child_session_id: "child-1",
    child_subagent_id: "sub-1",
    child_role: "leaf",
    child_goal: secret,
  });

  expect(readHookEvent(failed, undefined)?.hasTurnFailed).toBe(true);
  expect(readHookEvent(interrupted, undefined)?.hasTurnFailed).toBe(false);
  expect(readHookEvent(started, undefined)?.childSession).toBe("child-1");
  for (const body of [failed, started]) {
    expect(JSON.stringify(readHookEvent(body, undefined))).not.toContain(secret);
  }
});

test("a call that hermes saw fail says so", () => {
  const failed = hookBody(
    "first",
    "post_tool_call",
    { tool_call_id: "call-1", status: "error", error_message: secret },
    { name: "terminal", input: { command: secret } },
  );

  expect(readHookEvent(failed, undefined)?.hasToolFailed).toBe(true);
  expect(JSON.stringify(readHookEvent(failed, undefined))).not.toContain(secret);
});

test("a file tool says the name of its file and never its folder, and another tool its label", () => {
  const labels = [
    ["read_file", { path: "/Users/someone/blossom/crates/reducer.rs", offset: 1 }],
    ["write_file", { path: "notes/report.txt", content: secret }],
    ["patch", { path: "~/blossom/README.md", old_string: secret, new_string: secret }],
    ["patch", { mode: "patch", patch: secret }],
    ["terminal", { command: secret, background: false }],
    ["search_files", { pattern: secret }],
    ["delegate_task", { goal: secret }],
    ["clarify", { question: secret }],
    ["mcp_linear_save_issue", { title: secret }],
  ] as const;

  const read = labels.map(
    ([name, input]) =>
      readHookEvent(hookBody("first", "pre_tool_call", {}, { name, input }), undefined)?.toolLabel,
  );

  expect(read).toEqual([
    "Read reducer.rs",
    "Write report.txt",
    "Edit README.md",
    "Editing a file",
    "Running a command",
    "Searching the code",
    "Running a subagent",
    "Asking a question",
    "Using mcp_linear_save_issue",
  ]);
  expect(JSON.stringify(read)).not.toContain(secret);
});
