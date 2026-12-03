import { expect, test } from "bun:test";
import { readHookEvent } from "../source/hook/payload.ts";
import { hookBody, inputOf } from "./body.ts";

const secret = "the prompt of the user";

test("a body gives its session, the event its hook names, its few fields and the process", () => {
  const body = hookBody("sess_1a2b3c4d", "tool_call_before", {
    tool: "bash",
    call: "call-1",
    arguments: JSON.stringify({ command: secret, description: "List the files" }),
  });

  expect(readHookEvent(body, 4821)).toEqual({
    sessionIdentifier: "sess_1a2b3c4d",
    name: "tool_call_before",
    toolCallIdentifier: "call-1",
    toolName: "bash",
    toolLabel: "List the files",
    hasToolFailed: false,
    folder: "/Users/someone/blossom",
    promptTitle: undefined,
    waitReason: undefined,
    turnStatus: undefined,
    subagentIdentifier: undefined,
    processIdentifier: 4821,
    terminal: undefined,
  });
  expect(JSON.stringify(readHookEvent(body, 4821))).not.toContain(secret);
});

test("a body without an event or a session, or with one too long, is nothing", () => {
  const bodies = [
    {},
    { event: "turn_end" },
    { session: "first" },
    hookBody("", "turn_end"),
    hookBody("x".repeat(129), "turn_end"),
    hookBody("first", "e".repeat(65)),
    "event=turn_end&session=first",
    null,
  ];

  for (const body of bodies) {
    expect(readHookEvent(body, undefined)).toBeUndefined();
  }
});

test("the message titles the session with its first line, and only on the event of a message", () => {
  const message = hookBody("first", "message_submit", { message: `Rename the panel\n${secret}` });
  const elsewhere = hookBody("first", "subagent_spawn", { message: "Not a title" });
  const commandToTheAgent = hookBody("first", "message_submit", { message: "/compact" });
  const truncated = hookBody("first", "message_submit", {
    message: `${"Fix the notch ".repeat(400)}...[truncated]`,
  });

  expect(readHookEvent(message, undefined)?.promptTitle).toBe("Rename the panel");
  expect(JSON.stringify(readHookEvent(message, undefined))).not.toContain(secret);
  expect(readHookEvent(elsewhere, undefined)?.promptTitle).toBeUndefined();
  expect(readHookEvent(commandToTheAgent, undefined)?.promptTitle).toBeUndefined();
  expect(readHookEvent(truncated, undefined)?.promptTitle).toBe(
    "Fix the notch Fix the notch Fix the notch Fix the notch…",
  );
});

test("the input of an event gives the reason of a wait, the status of a turn and a subagent", () => {
  const waiting = hookBody(
    "first",
    "waiting_for_user",
    inputOf({ from: "in_progress", to: "waiting", reason: "approval" }),
  );
  const ended = hookBody(
    "first",
    "turn_end",
    inputOf({ status: "failed", error: secret, usage: { input_tokens: 3 } }),
  );
  const idle = hookBody(
    "first",
    "session_idle",
    inputOf({ from: "in_progress", to: "idle", last_turn_status: "completed", status: "failed" }),
  );
  const spawned = hookBody(
    "first",
    "subagent_spawn",
    inputOf({ agent_id: "agent_1", prompt_preview: secret, prompt_truncated: false }),
  );

  expect(readHookEvent(waiting, undefined)?.waitReason).toBe("approval");
  expect(readHookEvent(ended, undefined)?.turnStatus).toBe("failed");
  expect(readHookEvent(idle, undefined)?.turnStatus).toBe("completed");
  expect(readHookEvent(spawned, undefined)?.subagentIdentifier).toBe("agent_1");
  for (const body of [ended, spawned]) {
    expect(JSON.stringify(readHookEvent(body, undefined))).not.toContain(secret);
  }
});

test("an input that is not an object of json gives nothing of it, and the event still reads", () => {
  for (const input of ["", "not json", "[1]", '{"reason":', "null", '"approval"']) {
    const event = readHookEvent(hookBody("first", "waiting_for_user", { input }), undefined);

    expect(event?.name).toBe("waiting_for_user");
    expect(event?.waitReason).toBeUndefined();
  }
});

test("a call that failed says so, and only the answer false does", () => {
  const failed = hookBody("first", "tool_call_after", { tool: "bash", success: "false" });
  const passed = hookBody("first", "tool_call_after", { tool: "bash", success: "true" });
  const unknown = hookBody("first", "tool_call_after", { tool: "bash" });

  expect(readHookEvent(failed, undefined)?.hasToolFailed).toBe(true);
  expect(readHookEvent(passed, undefined)?.hasToolFailed).toBe(false);
  expect(readHookEvent(unknown, undefined)?.hasToolFailed).toBe(false);
});

test("a command says its description, and a file tool the name of its file and never its folder", () => {
  const labels = [
    ["bash", { command: secret, description: "Run the tests" }],
    ["Bash", { command: secret }],
    ["exec_shell", { command: secret, description: "Build\nthe app" }],
    ["read", { path: "/Users/someone/blossom/crates/reducer.rs" }],
    ["read_file", { path: "crates/notch.swift" }],
    ["edit", { path: "/Users/someone/blossom/README.md", edits: [{ oldText: secret }] }],
    ["write_file", { path: "/tmp/new.txt", content: secret }],
    ["write", { content: secret }],
    ["grep_files", { pattern: secret }],
    ["mcp__linear__save_issue", { title: secret }],
    ["custom_tool", { anything: secret }],
  ] as const;

  const read = labels.map(
    ([tool, input]) =>
      readHookEvent(
        hookBody("first", "tool_call_before", { tool, arguments: JSON.stringify(input) }),
        undefined,
      )?.toolLabel,
  );

  expect(read).toEqual([
    "Run the tests",
    "Running a command",
    "Build the app",
    "Read reducer.rs",
    "Read notch.swift",
    "Edit README.md",
    "Write new.txt",
    "Writing a file",
    "Searching the code",
    "Using linear",
    "Using custom_tool",
  ]);
  expect(JSON.stringify(read)).not.toContain(secret);
});

test("arguments cut short by codewhale give the label of the tool, never a guess at the file", () => {
  const whole = JSON.stringify({ content: secret.repeat(1000), path: "/a/kept.rs" });
  const cut = `${whole.slice(0, 9_986)}...[truncated]`;

  const label = readHookEvent(
    hookBody("first", "tool_call_before", { tool: "write_file", arguments: cut }),
    undefined,
  )?.toolLabel;

  expect(label).toBe("Writing a file");
});

test("the terminal reaches only the event of a message", () => {
  const terminal = { device: "/dev/ttys004", program: "Apple_Terminal" };

  expect(readHookEvent(hookBody("first", "message_submit"), 1, terminal)?.terminal).toEqual(
    terminal,
  );
  expect(readHookEvent(hookBody("first", "turn_end"), 1, terminal)?.terminal).toBeUndefined();
});
