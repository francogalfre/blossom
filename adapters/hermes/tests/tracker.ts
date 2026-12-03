import { expect, test } from "bun:test";
import { SessionTracker } from "../source/session/tracker.ts";
import { eventOf, hookBody } from "./body.ts";
import { RecordingHost } from "./host.ts";

function scene(): { host: RecordingHost; tracker: SessionTracker } {
  const host = new RecordingHost();
  return { host, tracker: new SessionTracker(host, "hermes", () => true) };
}

function turn(sessionIdentifier: string): object {
  return hookBody(sessionIdentifier, "pre_llm_call", {
    user_message: "Fix the flaky notch tests\nwith the whole log pasted below",
    is_first_turn: true,
  });
}

function tool(
  sessionIdentifier: string,
  eventName: string,
  call: string,
  name: string,
  input: Record<string, unknown> = {},
  status = "ok",
): object {
  return hookBody(sessionIdentifier, eventName, { tool_call_id: call, status }, { name, input });
}

function asking(sessionIdentifier: string, eventName: string, kind: string): object {
  return hookBody(sessionIdentifier, eventName, { kind, request_id: "r1", prompt: "redacted" });
}

function turnEnd(sessionIdentifier: string, failed = false): object {
  return hookBody(sessionIdentifier, "on_session_end", {
    completed: !failed,
    failed,
    interrupted: false,
  });
}

test("a session starts with its turn, names itself, completes its turn and closes when finalized", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(turn("first")));
  tracker.observe(eventOf(hookBody("first", "post_llm_call")));
  tracker.observe(eventOf(turnEnd("first")));
  tracker.observe(eventOf(turn("first")));
  tracker.observe(eventOf(turnEnd("first")));
  tracker.observe(eventOf(hookBody("first", "on_session_finalize", { platform: "cli" })));

  expect(host.calls).toEqual([
    "started first hermes",
    "completed first",
    "working first",
    "completed first",
    "closed first",
  ]);
  expect(host.work).toContain("first titled Fix the flaky notch tests of undefined");
});

test("events of a session that never started a turn start nothing", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(tool("first", "pre_tool_call", "call-1", "terminal")));
  tracker.observe(eventOf(turnEnd("first")));
  tracker.observe(eventOf(hookBody("first", "on_session_finalize")));

  expect(host.calls).toEqual([]);
});

test("tool calls are steps paired by their call, and one that failed is shown failed", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(turn("first")));
  tracker.observe(
    eventOf(tool("first", "pre_tool_call", "call-1", "read_file", { path: "/a/b.rs" })),
  );
  tracker.observe(eventOf(tool("first", "pre_tool_call", "call-2", "terminal")));
  tracker.observe(eventOf(tool("first", "post_tool_call", "call-2", "terminal", {}, "error")));
  tracker.observe(eventOf(tool("first", "post_tool_call", "call-1", "read_file")));
  tracker.observe(eventOf(tool("first", "pre_tool_call", "call-3", "terminal")));
  tracker.observe(eventOf(turnEnd("first", true)));

  expect(host.work.filter((line) => line.includes(" plans"))).toEqual([
    "first plans Read b.rs:in_progress",
    "first plans Read b.rs:in_progress Running a command:in_progress",
    "first plans Read b.rs:in_progress Running a command:failed",
    "first plans Read b.rs:completed Running a command:failed",
    "first plans Read b.rs:completed Running a command:failed Running a command:in_progress",
    "first plans Read b.rs:completed Running a command:failed Running a command:failed",
  ]);
  expect(host.calls).toEqual(["started first hermes", "failed first"]);
});

test("an approval, a question or a password needs you until it is answered, and other kinds do not", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(turn("first")));
  for (const kind of ["approval", "clarify", "sudo", "elicitation"]) {
    tracker.observe(eventOf(asking("first", "on_human_input_request", kind)));
    tracker.observe(eventOf(asking("first", "on_human_input_resolved", kind)));
  }

  expect(host.calls).toEqual([
    "started first hermes",
    "requires_action first",
    "working first",
    "requires_action first",
    "working first",
    "requires_action first",
    "working first",
  ]);
});

test("a prompt that comes after the turn ended leaves the session done", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(turn("first")));
  tracker.observe(eventOf(turnEnd("first")));
  tracker.observe(eventOf(asking("first", "on_human_input_request", "approval")));
  tracker.observe(eventOf(asking("first", "on_human_input_resolved", "approval")));

  expect(host.calls).toEqual(["started first hermes", "completed first"]);
});

test("subagents are counted from their start to their stop, and their own sessions never show", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(turn("first")));
  for (const child of ["child-1", "child-2"]) {
    tracker.observe(eventOf(hookBody("first", "subagent_start", { child_session_id: child })));
  }
  tracker.observe(eventOf(turn("child-1")));
  tracker.observe(eventOf(tool("child-1", "pre_tool_call", "call-9", "terminal")));
  tracker.observe(eventOf(hookBody("child-2", "on_session_finalize")));
  tracker.observe(eventOf(hookBody("first", "subagent_stop", { child_status: "completed" })));
  tracker.observe(eventOf(hookBody("first", "subagent_stop", { child_status: "failed" })));
  tracker.observe(eventOf(hookBody("first", "subagent_stop", { child_status: "failed" })));
  tracker.observe(eventOf(hookBody("first", "subagent_start", { child_session_id: "child-3" })));
  tracker.observe(eventOf(turnEnd("first")));

  expect(host.calls).toEqual(["started first hermes", "completed first"]);
  expect(host.work.filter((line) => line.includes(" runs "))).toEqual([
    "first runs 1",
    "first runs 2",
    "first runs 1",
    "first runs 0",
    "first runs 1",
    "first runs 0",
  ]);
});

test("the sixty-fifth session closes the one heard from least recently", () => {
  const { host, tracker } = scene();

  for (let index = 0; index < 65; index += 1) {
    tracker.observe(eventOf(turn(`session-${index}`)));
    if (index === 0) {
      continue;
    }
    tracker.observe(eventOf(tool("session-0", "pre_tool_call", `call-${index}`, "terminal")));
  }

  expect(host.calls).toContain("closed session-1");
  expect(host.calls).not.toContain("closed session-0");
});
