import { expect, test } from "bun:test";
import { readHookEvent } from "../source/hook/payload.ts";
import { hookBody } from "./body.ts";

const secret = "the prompt of the user";

test("a body gives its session, the event its hook names, its few fields and the process", () => {
  const body = hookBody("first", "PreToolUse", {
    tool_name: "Bash",
    tool_call_id: "call-1",
    tool_input: { command: secret, description: "List the files" },
  });

  expect(readHookEvent(body, 4821)).toEqual({
    sessionIdentifier: "first",
    name: "PreToolUse",
    toolCallIdentifier: "call-1",
    toolName: "Bash",
    toolLabel: "List the files",
    folder: "/Users/someone/blossom",
    promptTitle: undefined,
    processIdentifier: 4821,
    terminal: undefined,
  });
  expect(JSON.stringify(readHookEvent(body, 4821))).not.toContain(secret);
});

test("the event is the one the hook names, not one the payload carries", () => {
  const body = {
    event: "PostToolUse",
    payload: { session_id: "first", hook_event_name: "SessionEnd" },
  };

  expect(readHookEvent(body, undefined)?.name).toBe("PostToolUse");
});

test("a prompt of parts gives the first line of its text as the title, and nothing else", () => {
  const body = hookBody("first", "UserPromptSubmit", {
    prompt: [
      { type: "text", text: "Fix the flaky " },
      { type: "image_url", imageUrl: { url: "kimi-file://picture" } },
      { type: "text", text: `notch tests\n${secret}` },
    ],
    is_steer: false,
  });

  expect(readHookEvent(body, undefined)?.promptTitle).toBe("Fix the flaky notch tests");
  expect(JSON.stringify(readHookEvent(body, undefined))).not.toContain(secret);
});

test("a prompt written as text titles the session too, and only on the event of a prompt", () => {
  const prompt = hookBody("first", "UserPromptSubmit", { prompt: `Rename the panel\n${secret}` });
  const elsewhere = hookBody("first", "UserPromptQueued", { prompt: "Not a title" });
  const commandToTheAgent = hookBody("first", "UserPromptSubmit", { prompt: "/compact" });

  expect(readHookEvent(prompt, undefined)?.promptTitle).toBe("Rename the panel");
  expect(readHookEvent(elsewhere, undefined)?.promptTitle).toBeUndefined();
  expect(readHookEvent(commandToTheAgent, undefined)?.promptTitle).toBeUndefined();
});

test("the end of a turn keeps nothing of its answer or of its transcript", () => {
  const body = hookBody("first", "Stop", {
    turn_id: 3,
    step: 2,
    first_step_of_turn: false,
    finish_reason: "stop",
    response_text: secret,
    transcript_path: `/Users/someone/.kimi-code/sessions/${secret}/wire.jsonl`,
    stop_hook_active: false,
  });

  expect(JSON.stringify(readHookEvent(body, undefined))).not.toContain(secret);
});

test("a command and a subagent say their description, and a file tool the name of its file", () => {
  const labels = [
    ["Bash", { command: secret, description: "Run the tests" }],
    ["Bash", { command: secret }],
    ["Agent", { prompt: secret, description: "Explore the reducer", subagent_type: "coder" }],
    ["Read", { path: "/Users/someone/blossom/crates/reducer.rs" }],
    ["Edit", { path: "notch.swift", old_string: secret, new_string: secret }],
    ["Write", { path: "/a/plan.md", content: secret }],
    ["Read", "not an object"],
    ["Glob", { pattern: secret }],
    ["Grep", { pattern: secret }],
    ["FetchURL", { url: secret }],
    ["WebSearch", { query: secret }],
    ["AskUserQuestion", { questions: [{ question: secret }] }],
    ["TodoList", {}],
    ["mcp__linear__save_issue", { title: secret }],
  ].map(([toolName, toolInput]) =>
    readHookEvent(
      hookBody("first", "PreToolUse", { tool_name: toolName, tool_input: toolInput }),
      undefined,
    ),
  );

  expect(labels.map((event) => event?.toolLabel)).toEqual([
    "Run the tests",
    "Running a command",
    "Explore the reducer",
    "Read reducer.rs",
    "Edit notch.swift",
    "Write plan.md",
    "Reading a file",
    "Finding files",
    "Searching the code",
    "Fetching a page",
    "Searching the web",
    "Asking a question",
    "Updating the plan",
    "Using linear",
  ]);
  expect(JSON.stringify(labels)).not.toContain(secret);
});

test("a field that is missing, not a string, empty or too long is no field", () => {
  const body = hookBody("first", "PreToolUse", {
    tool_name: ["Bash"],
    tool_call_id: 7,
    cwd: "x".repeat(4097),
  });

  expect(readHookEvent(body, undefined)).toMatchObject({
    toolName: undefined,
    toolCallIdentifier: undefined,
    toolLabel: undefined,
    folder: undefined,
  });
});

test("a body without a named event, a payload or a session is no event", () => {
  const bodies: unknown[] = [
    null,
    "Stop",
    [],
    { event: "Stop" },
    { payload: { session_id: "first" } },
    { event: 3, payload: { session_id: "first" } },
    { event: "Stop", payload: [] },
    { event: "Stop", payload: "first" },
    { event: "Stop", payload: { sessionId: "first" } },
    { event: "Stop", payload: { session_id: 1 } },
    { event: "Stop", payload: { session_id: "" } },
    { event: "Stop", payload: { session_id: "a".repeat(129) } },
  ];

  for (const body of bodies) {
    expect(readHookEvent(body, undefined)).toBeUndefined();
  }
  expect(readHookEvent(hookBody("a".repeat(128), "Stop"), undefined)).toBeDefined();
});

test("only the event of a prompt keeps the terminal its hook found", () => {
  const terminal = { program: "Apple_Terminal", device: "/dev/ttys004" };
  const prompt = hookBody("first", "UserPromptSubmit", { prompt: "hi" });
  const tool = hookBody("first", "PreToolUse", { tool_name: "Bash" });

  expect(readHookEvent(prompt, 4821, terminal)?.terminal).toEqual(terminal);
  expect(readHookEvent(tool, 4821, terminal)?.terminal).toBeUndefined();
});
