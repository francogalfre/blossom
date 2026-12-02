import { expect, test } from "bun:test";
import { readHookEvent } from "../source/hook/payload.ts";
import { hookBody } from "./body.ts";

const secret = "the prompt of the user";

test("a body gives its session, the event its hook names, its few fields and the process", () => {
  const body = hookBody("first", "pre_tool", {
    tool_name: "file_system.read_file",
    tool_call_id: "call-1",
    tool_input: { file_path: `/Users/someone/${secret}/notch.swift` },
  });

  expect(readHookEvent(body, 4821)).toEqual({
    sessionIdentifier: "first",
    parentIdentifier: undefined,
    name: "pre_tool",
    toolCallIdentifier: "call-1",
    toolName: "file_system.read_file",
    toolLabel: "Read notch.swift",
    hasToolFailed: false,
    folder: "/Users/someone/blossom",
    promptTitle: undefined,
    notificationType: undefined,
    processIdentifier: 4821,
    terminal: undefined,
  });
  expect(JSON.stringify(readHookEvent(body, 4821))).not.toContain(secret);
});

test("the event is the one the hook names, not one the payload carries", () => {
  const body = {
    event: "post_tool",
    payload: { session_id: "first", hook_event_name: "session_end" },
  };

  expect(readHookEvent(body, undefined)?.name).toBe("post_tool");
});

test("a prompt gives the first line of its text as the title, and nothing else of it", () => {
  const body = hookBody("first", "pre_agent", {
    agent_name: "main",
    turn_id: "turn-1",
    prompt: `Fix the flaky notch tests\n${secret}`,
  });
  const elsewhere = hookBody("first", "pre_llm", { prompt: "Not a title" });

  expect(readHookEvent(body, undefined)?.promptTitle).toBe("Fix the flaky notch tests");
  expect(readHookEvent(elsewhere, undefined)?.promptTitle).toBeUndefined();
  expect(JSON.stringify(readHookEvent(body, undefined))).not.toContain(secret);
});

test("a subagent names its parent, a notification its type and a tool whether it failed", () => {
  const child = hookBody("child", "pre_agent", {
    parent_session_id: "first",
    prompt: `Review the diff\n${secret}`,
  });
  const notification = hookBody("first", "notification", {
    notification_type: "approval_requested",
    message: secret,
    agent_name: "main",
    tool_name: "file_system.bash",
  });
  const failed = hookBody("first", "post_tool", {
    tool_name: "file_system.bash",
    tool_call_id: "call-1",
    tool_status: "failure",
    tool_error: secret,
  });
  const ran = hookBody("first", "post_tool", { tool_status: "success", tool_output_text: secret });

  expect(readHookEvent(child, undefined)?.parentIdentifier).toBe("first");
  expect(readHookEvent(notification, undefined)?.notificationType).toBe("approval_requested");
  expect(readHookEvent(failed, undefined)?.hasToolFailed).toBe(true);
  expect(readHookEvent(ran, undefined)?.hasToolFailed).toBe(false);
  expect(
    JSON.stringify([child, notification, failed, ran].map((body) => readHookEvent(body, 1))),
  ).not.toContain(secret);
});

test("the end of a turn keeps nothing of its answer", () => {
  const body = hookBody("first", "post_agent", {
    agent_name: "main",
    turn_id: "turn-1",
    response_text: secret,
  });

  expect(JSON.stringify(readHookEvent(body, undefined))).not.toContain(secret);
});

test("a file tool says the name of its file, and any other tool a label", () => {
  const labels = [
    ["file_system.read_file", { file_path: "/Users/someone/blossom/crates/reducer.rs" }],
    ["file_system.edit", { file_path: "notch.swift", old_string: secret, new_string: secret }],
    ["file_system.write_file", { file_path: "/a/plan.md", content: secret }],
    ["file_system.read_file", "not an object"],
    ["file_system.bash", { command: secret }],
    ["process.start", { command: secret }],
    ["agents.spawn", { name: "reviewer", message: secret }],
    ["agents.send_message", { agent_path: "reviewer", message: secret }],
    ["web_search", { query: secret }],
    ["mcp_linear.create_issue", { title: secret }],
  ].map(([toolName, toolInput]) =>
    readHookEvent(
      hookBody("first", "pre_tool", { tool_name: toolName, tool_input: toolInput }),
      undefined,
    ),
  );

  expect(labels.map((event) => event?.toolLabel)).toEqual([
    "Read reducer.rs",
    "Edit notch.swift",
    "Write plan.md",
    "Reading a file",
    "Running a command",
    "Running a command",
    "Running a subagent",
    "Running a subagent",
    "Searching the web",
    "Using create_issue",
  ]);
  expect(JSON.stringify(labels)).not.toContain(secret);
});

test("only the event of a prompt keeps the terminal its hook found", () => {
  const terminal = { program: "Apple_Terminal", device: "/dev/ttys004" };
  const prompt = hookBody("first", "pre_agent", { prompt: "hi" });
  const tool = hookBody("first", "pre_tool", { tool_name: "file_system.bash" });

  expect(readHookEvent(prompt, 4821, terminal)?.terminal).toEqual(terminal);
  expect(readHookEvent(tool, 4821, terminal)?.terminal).toBeUndefined();
});

test("a field that is missing, not a string, empty or too long is no field", () => {
  const body = hookBody("first", "pre_tool", {
    tool_name: ["file_system.bash"],
    tool_call_id: 7,
    parent_session_id: "",
    cwd: "x".repeat(4097),
    notification_type: "x".repeat(65),
  });

  expect(readHookEvent(body, undefined)).toMatchObject({
    toolName: undefined,
    toolCallIdentifier: undefined,
    toolLabel: undefined,
    parentIdentifier: undefined,
    folder: undefined,
    notificationType: undefined,
  });
});

test("a body without a named event, a payload or a session is no event", () => {
  const bodies: unknown[] = [
    null,
    "post_agent",
    [],
    { event: "post_agent" },
    { payload: { session_id: "first" } },
    { event: 3, payload: { session_id: "first" } },
    { event: "post_agent", payload: [] },
    { event: "post_agent", payload: "first" },
    { event: "post_agent", payload: { sessionId: "first" } },
    { event: "post_agent", payload: { session_id: 1 } },
    { event: "post_agent", payload: { session_id: "" } },
    { event: "post_agent", payload: { session_id: "a".repeat(129) } },
  ];

  for (const body of bodies) {
    expect(readHookEvent(body, undefined)).toBeUndefined();
  }
  expect(readHookEvent(hookBody("a".repeat(128), "post_agent"), undefined)).toBeDefined();
});
