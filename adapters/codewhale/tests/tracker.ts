import { expect, test } from "bun:test";
import { SessionTracker } from "../source/session/tracker.ts";
import { eventOf, hookBody, inputOf } from "./body.ts";
import { RecordingHost } from "./host.ts";

function scene(): { host: RecordingHost; tracker: SessionTracker } {
  const host = new RecordingHost();
  return { host, tracker: new SessionTracker(host, "codewhale", () => true) };
}

function message(sessionIdentifier: string, folder = "/Users/someone/blossom"): object {
  return hookBody(sessionIdentifier, "message_submit", {
    workspace: folder,
    message: "Fix the flaky notch tests\nwith the whole log pasted below",
  });
}

function before(sessionIdentifier: string, call: string, tool: string, input = {}): object {
  return hookBody(sessionIdentifier, "tool_call_before", {
    tool,
    call,
    arguments: JSON.stringify(input),
  });
}

function after(sessionIdentifier: string, call: string, tool: string, success = "true"): object {
  return hookBody(sessionIdentifier, "tool_call_after", { tool, call, success });
}

function waiting(sessionIdentifier: string, reason: string): object {
  return hookBody(
    sessionIdentifier,
    "waiting_for_user",
    inputOf({ from: "in_progress", to: "waiting", reason }),
  );
}

function turnEnd(sessionIdentifier: string, status = "completed"): object {
  return hookBody(sessionIdentifier, "turn_end", inputOf({ status, error: null }));
}

function subagent(sessionIdentifier: string, eventName: string, agent: string): object {
  return hookBody(sessionIdentifier, eventName, inputOf({ agent_id: agent, status: "completed" }));
}

test("a session starts with its message, names itself and works until its turn ends", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(message("first")));
  tracker.observe(eventOf(hookBody("first", "session_busy")));
  tracker.observe(eventOf(turnEnd("first")));
  tracker.observe(eventOf(hookBody("first", "session_end")));

  expect(host.calls).toEqual(["started first codewhale", "completed first", "closed first"]);
  expect(host.work).toContain("first titled Fix the flaky notch tests of blossom");
});

test("events of a session that never sent a message start nothing", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(hookBody("first", "session_busy")));
  tracker.observe(eventOf(before("first", "call-1", "bash")));
  tracker.observe(eventOf(turnEnd("first")));
  tracker.observe(eventOf(hookBody("first", "session_end")));

  expect(host.calls).toEqual([]);
});

test("tool calls are steps paired by their call, and one that failed is shown failed", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(message("first")));
  tracker.observe(eventOf(before("first", "call-1", "read", { path: "/a/reducer.rs" })));
  tracker.observe(eventOf(before("first", "call-2", "bash", { description: "Run the tests" })));
  tracker.observe(eventOf(after("first", "call-2", "bash", "false")));
  tracker.observe(eventOf(after("first", "call-1", "read")));

  expect(host.work.filter((line) => line.includes(" plans"))).toEqual([
    "first plans Read reducer.rs:in_progress",
    "first plans Read reducer.rs:in_progress Run the tests:in_progress",
    "first plans Read reducer.rs:in_progress Run the tests:failed",
    "first plans Read reducer.rs:completed Run the tests:failed",
  ]);
  expect(host.work.filter((line) => line.includes(" does "))).toEqual([
    'first does "Read reducer.rs"',
    'first does "Run the tests"',
    'first does "Read reducer.rs"',
    'first does ""',
  ]);
});

test("a step still running when the turn ends is failed, and the next turn starts with none", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(message("first")));
  tracker.observe(eventOf(before("first", "call-1", "bash")));
  tracker.observe(eventOf(turnEnd("first", "failed")));
  tracker.observe(eventOf(message("first")));

  expect(host.calls).toEqual(["started first codewhale", "failed first", "working first"]);
  expect(host.work.filter((line) => line.includes(" plans"))).toEqual([
    "first plans Running a command:in_progress",
    "first plans Running a command:failed",
    "first plans",
  ]);
});

test("an approval or a question needs you, a goal continuation does not, and work resumes after", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(message("first")));
  tracker.observe(eventOf(waiting("first", "approval")));
  tracker.observe(eventOf(hookBody("first", "session_busy")));
  tracker.observe(eventOf(waiting("first", "user_input")));
  tracker.observe(eventOf(hookBody("first", "session_busy")));
  tracker.observe(eventOf(waiting("first", "goal_continuation")));
  tracker.observe(eventOf(waiting("first", "something_new")));

  expect(host.calls).toEqual([
    "started first codewhale",
    "requires_action first",
    "working first",
    "requires_action first",
    "working first",
  ]);
});

test("a wait that comes after the turn ended leaves the session done", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(message("first")));
  tracker.observe(eventOf(turnEnd("first")));
  tracker.observe(eventOf(waiting("first", "approval")));
  tracker.observe(eventOf(after("first", "call-1", "bash")));

  expect(host.calls).toEqual(["started first codewhale", "completed first"]);
});

test("idleness ends a turn that is still open with the status it names, and nothing after an end", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(message("first")));
  tracker.observe(
    eventOf(hookBody("first", "session_idle", inputOf({ last_turn_status: "failed" }))),
  );
  tracker.observe(eventOf(message("first")));
  tracker.observe(eventOf(turnEnd("first")));
  tracker.observe(
    eventOf(hookBody("first", "session_idle", inputOf({ last_turn_status: "failed" }))),
  );
  tracker.observe(eventOf(message("first")));
  tracker.observe(eventOf(hookBody("first", "session_error")));

  expect(host.calls).toEqual([
    "started first codewhale",
    "failed first",
    "working first",
    "completed first",
    "working first",
    "failed first",
  ]);
});

test("subagents are counted by their identifier, and one that ends unseen changes nothing", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(message("first")));
  tracker.observe(eventOf(subagent("first", "subagent_spawn", "agent_1")));
  tracker.observe(eventOf(subagent("first", "subagent_spawn", "agent_2")));
  tracker.observe(eventOf(subagent("first", "subagent_spawn", "agent_2")));
  tracker.observe(eventOf(subagent("first", "subagent_complete", "agent_9")));
  tracker.observe(eventOf(subagent("first", "subagent_complete", "agent_1")));
  tracker.observe(eventOf(turnEnd("first")));
  tracker.observe(eventOf(subagent("first", "subagent_complete", "agent_2")));

  expect(host.work.filter((line) => line.includes(" runs "))).toEqual([
    "first runs 1",
    "first runs 2",
    "first runs 1",
    "first runs 0",
  ]);
});

test("the terminal a message found places the session once, and again only when it changes", () => {
  const { host, tracker } = scene();
  const terminal = { device: "/dev/ttys004", program: "Apple_Terminal" };

  tracker.observe(eventOf(message("first"), 4821, terminal));
  tracker.observe(eventOf(message("first"), 4821, terminal));
  tracker.observe(eventOf(message("first"), 4821, { ...terminal, program: "tmux" }));
  tracker.observe(eventOf(hookBody("first", "session_end")));
  tracker.observe(eventOf(message("first"), 4821, { ...terminal, program: "tmux" }));

  expect(host.places).toEqual([
    "first in Apple_Terminal /dev/ttys004",
    "first in tmux /dev/ttys004",
    "first in tmux /dev/ttys004",
  ]);
});

test("the sixty-fifth session closes the one heard from least recently", () => {
  const { host, tracker } = scene();

  for (let index = 0; index < 65; index += 1) {
    tracker.observe(eventOf(message(`session-${index}`)));
    if (index === 0) {
      continue;
    }
    tracker.observe(eventOf(hookBody("session-0", "session_busy")));
  }

  expect(host.calls).toContain("closed session-1");
  expect(host.calls).not.toContain("closed session-0");
});
