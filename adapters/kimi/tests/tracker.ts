import { expect, test } from "bun:test";
import { SessionTracker } from "../source/session/tracker.ts";
import { eventOf, hookBody } from "./body.ts";
import { RecordingHost } from "./host.ts";

function scene(): { host: RecordingHost; tracker: SessionTracker } {
  const host = new RecordingHost();
  return { host, tracker: new SessionTracker(host, "kimi", () => true) };
}

function prompt(sessionIdentifier: string, folder = "/Users/someone/blossom"): object {
  return hookBody(sessionIdentifier, "UserPromptSubmit", {
    cwd: folder,
    prompt: [{ type: "text", text: "Fix the flaky notch tests\nwith the whole log pasted below" }],
    is_steer: false,
  });
}

function tool(
  sessionIdentifier: string,
  eventName: string,
  call: string,
  toolName: string,
  toolInput: Record<string, unknown> = {},
): object {
  return hookBody(sessionIdentifier, eventName, {
    tool_name: toolName,
    tool_call_id: call,
    tool_input: toolInput,
  });
}

function stop(sessionIdentifier: string): object {
  return hookBody(sessionIdentifier, "Stop", {
    turn_id: 1,
    step: 1,
    first_step_of_turn: true,
    finish_reason: "stop",
    response_text: "Done",
    transcript_path: "/Users/someone/.kimi-code/sessions/first/wire.jsonl",
    stop_hook_active: false,
  });
}

function permission(sessionIdentifier: string, eventName: string): object {
  return hookBody(sessionIdentifier, eventName, {
    agent_id: "main",
    turn_id: 1,
    tool_call_id: "call-1",
    tool_name: "Bash",
    action: "run command",
    display: { kind: "generic" },
    tool_input: {},
    decision: eventName === "PermissionResult" ? "approved" : undefined,
  });
}

function subagent(sessionIdentifier: string, eventName: string): object {
  return hookBody(sessionIdentifier, eventName, { agent_name: "coder", prompt: "Explore" });
}

test("a prompt starts the session, named after its first line and its folder, working", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));

  expect(host.calls).toEqual(["started first kimi"]);
  expect(host.work).toEqual(["first titled Fix the flaky notch tests of blossom"]);
});

test("a turn goes from working to done, with its tool as the activity and a step", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "call-1", "Read", { path: "/a/notch.rs" })));
  tracker.observe(eventOf(tool("first", "PostToolUse", "call-1", "Read")));
  tracker.observe(eventOf(stop("first")));

  expect(host.calls).toEqual(["started first kimi", "completed first"]);
  expect(host.work.slice(1)).toEqual([
    "first plans Read notch.rs:in_progress",
    'first does "Read notch.rs"',
    "first plans Read notch.rs:completed",
    'first does ""',
  ]);
});

test("a failed tool is a failed step, and a turn that ends on an error is failed", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "call-1", "Bash")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "call-2", "Grep")));
  tracker.observe(eventOf(tool("first", "PostToolUseFailure", "call-1", "Bash")));
  tracker.observe(
    eventOf(hookBody("first", "StopFailure", { error_type: "RateLimit", error_message: "x" })),
  );

  expect(host.calls).toEqual(["started first kimi", "failed first"]);
  expect(host.work.filter((line) => line.includes("plans")).at(-1)).toBe(
    "first plans Running a command:failed Searching the code:failed",
  );
});

test("an interrupt ends the turn as done", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(hookBody("first", "Interrupt", { turn_id: 1, reason: "cancelled" })));

  expect(host.calls).toEqual(["started first kimi", "completed first"]);
});

test("a permission prompt needs the user until its result, and is never answered", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "call-1", "Bash")));
  tracker.observe(eventOf(permission("first", "PermissionRequest")));
  tracker.observe(eventOf(permission("first", "PermissionResult")));
  tracker.observe(eventOf(tool("first", "PostToolUse", "call-1", "Bash")));
  tracker.observe(eventOf(stop("first")));

  expect(host.calls).toEqual([
    "started first kimi",
    "requires_action first",
    "working first",
    "completed first",
  ]);
});

test("a question needs the user while it is asked", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "call-1", "AskUserQuestion")));
  tracker.observe(eventOf(tool("first", "PostToolUse", "call-1", "AskUserQuestion")));

  expect(host.calls).toEqual(["started first kimi", "requires_action first", "working first"]);
});

test("the end of a subagent's turn is not the end of the session's", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "call-1", "Agent", { description: "Look" })));
  tracker.observe(eventOf(subagent("first", "SubagentStart")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "call-2", "Grep")));
  tracker.observe(eventOf(tool("first", "PostToolUse", "call-2", "Grep")));
  tracker.observe(eventOf(stop("first")));
  tracker.observe(eventOf(subagent("first", "SubagentStop")));
  tracker.observe(eventOf(tool("first", "PostToolUse", "call-1", "Agent")));
  tracker.observe(eventOf(stop("first")));

  expect(host.calls).toEqual(["started first kimi", "completed first"]);
  expect(host.work.filter((line) => line.includes("runs"))).toEqual([
    "first runs 1",
    "first runs 0",
  ]);
});

test("a subagent that fails or is stopped sends no stop of its own and leaves the count", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(subagent("first", "SubagentStart")));
  tracker.observe(eventOf(subagent("first", "SubagentStart")));
  tracker.observe(eventOf(hookBody("first", "StopFailure", { error_type: "x" })));
  tracker.observe(eventOf(hookBody("first", "Interrupt", { reason: "cancelled" })));
  tracker.observe(eventOf(stop("first")));

  expect(host.calls).toEqual(["started first kimi", "completed first"]);
  expect(host.work.filter((line) => line.includes("runs"))).toEqual([
    "first runs 1",
    "first runs 2",
    "first runs 1",
    "first runs 0",
  ]);
});

test("an interrupt with subagents running ends them first, then the turn", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(subagent("first", "SubagentStart")));
  tracker.observe(eventOf(hookBody("first", "Interrupt", { reason: "cancelled" })));
  tracker.observe(eventOf(hookBody("first", "Interrupt", { reason: "cancelled" })));

  expect(host.calls).toEqual(["started first kimi", "completed first"]);
});

test("the next prompt starts a new turn with no steps of the last one", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "call-1", "Glob")));
  tracker.observe(eventOf(tool("first", "PostToolUse", "call-1", "Glob")));
  tracker.observe(eventOf(stop("first")));
  tracker.observe(eventOf(prompt("first")));

  expect(host.calls).toEqual(["started first kimi", "completed first", "working first"]);
  expect(host.work.at(-1)).toBe("first plans");
});

test("a tool event of a finished turn does not make it work again", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(stop("first")));
  tracker.observe(eventOf(tool("first", "PostToolUse", "call-1", "Bash")));
  tracker.observe(eventOf(permission("first", "PermissionRequest")));

  expect(host.calls).toEqual(["started first kimi", "completed first"]);
});

test("events of a session it never saw start nothing, and its end closes it once", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(tool("first", "PreToolUse", "call-1", "Bash")));
  tracker.observe(eventOf(stop("first")));
  tracker.observe(eventOf(prompt("second")));
  tracker.observe(eventOf(hookBody("second", "SessionEnd", { reason: "exit" })));
  tracker.observe(eventOf(hookBody("second", "SessionEnd", { reason: "exit" })));

  expect(host.calls).toEqual(["started second kimi", "closed second"]);
});

test("sixty-four sessions at most, closing the one heard from least recently", () => {
  const { host, tracker } = scene();

  for (let index = 0; index < 65; index += 1) {
    tracker.observe(eventOf(prompt(`session-${index}`)));
    tracker.observe(eventOf(tool("session-0", "PreToolUse", `call-${index}`, "Bash")));
  }

  expect(host.calls).toContain("closed session-1");
  expect(host.calls).not.toContain("closed session-0");
});

test("a prompt places the session in the terminal its hook found, once for each terminal", () => {
  const { host, tracker } = scene();
  const terminal = { program: "Apple_Terminal", device: "/dev/ttys004" };

  tracker.observe(eventOf(prompt("first"), 4821, terminal));
  tracker.observe(eventOf(prompt("first"), 4821, terminal));
  tracker.observe(eventOf(prompt("first"), 4821, { ...terminal, device: "/dev/ttys005" }));
  tracker.observe(eventOf(prompt("second"), 4822));

  expect(host.places).toEqual([
    "first in Apple_Terminal /dev/ttys004",
    "first in Apple_Terminal /dev/ttys005",
  ]);
});
