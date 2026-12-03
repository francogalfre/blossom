import { expect, test } from "bun:test";
import { homedir } from "node:os";
import { SessionTracker } from "../source/session/tracker.ts";
import { eventOf, hookBody } from "./body.ts";
import { RecordingHost } from "./host.ts";

function scene(): { host: RecordingHost; tracker: SessionTracker } {
  const host = new RecordingHost();
  return { host, tracker: new SessionTracker(host, "cursor", () => true) };
}

function prompt(sessionIdentifier: string, folder = "/Users/someone/blossom"): object {
  return hookBody(sessionIdentifier, "beforeSubmitPrompt", { folder });
}

function tool(sessionIdentifier: string, eventName: string, toolName: string): object {
  return hookBody(sessionIdentifier, eventName, { tool_name: toolName });
}

test("a prompt starts the session, named after its folder, working", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));

  expect(host.calls).toEqual(["started first cursor"]);
  expect(host.work).toEqual(["first titled blossom"]);
});

test("a turn goes from working to done, with its tool as the activity and a step", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "preToolUse", "Shell")));
  tracker.observe(eventOf(tool("first", "postToolUse", "Shell")));
  tracker.observe(eventOf(hookBody("first", "stop", { status: "completed" })));

  expect(host.calls).toEqual(["started first cursor", "completed first"]);
  expect(host.work).toEqual([
    "first titled blossom",
    "first plans Running a command:in_progress",
    'first does "Running a command"',
    "first plans Running a command:completed",
    'first does ""',
  ]);
});

test("a turn that stops on an error fails, and the steps still running fail with it", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "preToolUse", "Read")));
  tracker.observe(eventOf(hookBody("first", "stop", { status: "error" })));

  expect(host.calls).toEqual(["started first cursor", "failed first"]);
  expect(host.work.at(-1)).toBe("first plans Reading a file:failed");
});

test("an aborted turn is done: it is the user's turn", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(hookBody("first", "stop", { status: "aborted" })));

  expect(host.calls).toEqual(["started first cursor", "completed first"]);
});

test("a failed tool ends its step failed, and a second call of a tool ends the oldest first", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "preToolUse", "Shell")));
  tracker.observe(eventOf(tool("first", "preToolUse", "Shell")));
  tracker.observe(eventOf(tool("first", "postToolUseFailure", "Shell")));

  expect(host.work.at(-1)).toBe(
    "first plans Running a command:failed Running a command:in_progress",
  );
});

test("the tool in use is the one that started last and still runs", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "preToolUse", "Read")));
  tracker.observe(eventOf(tool("first", "preToolUse", "Grep")));
  tracker.observe(eventOf(tool("first", "postToolUse", "Grep")));

  expect(host.work.filter((line) => line.includes(" does "))).toEqual([
    'first does "Reading a file"',
    'first does "Searching the code"',
    'first does "Reading a file"',
  ]);
});

test("the next prompt after a turn starts the steps again", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "preToolUse", "Shell")));
  tracker.observe(eventOf(tool("first", "postToolUse", "Shell")));
  tracker.observe(eventOf(hookBody("first", "stop", { status: "completed" })));
  tracker.observe(eventOf(prompt("first")));

  expect(host.calls).toEqual(["started first cursor", "completed first", "working first"]);
  expect(host.work.at(-1)).toBe("first plans");
});

test("a task counts as a running subagent until it ends or the turn stops", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "preToolUse", "Task")));
  tracker.observe(eventOf(tool("first", "preToolUse", "Task")));
  tracker.observe(eventOf(tool("first", "postToolUse", "Task")));
  tracker.observe(eventOf(hookBody("first", "stop", { status: "completed" })));

  expect(host.work.filter((line) => line.includes(" runs "))).toEqual([
    "first runs 1",
    "first runs 2",
    "first runs 1",
    "first runs 0",
  ]);
});

test("no event but a prompt starts a session, so tools of a session it never saw change nothing", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(tool("subagent", "preToolUse", "Shell")));
  tracker.observe(eventOf(tool("subagent", "postToolUse", "Shell")));
  tracker.observe(eventOf(hookBody("subagent", "stop", { status: "completed" })));
  tracker.observe(eventOf(hookBody("subagent", "sessionEnd")));
  tracker.observe(eventOf(hookBody("subagent", "sessionStart")));

  expect(host.calls).toEqual([]);
  expect(host.work).toEqual([]);
});

test("the end of the session closes it once, and a later prompt starts it again", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(hookBody("first", "sessionEnd")));
  tracker.observe(eventOf(hookBody("first", "sessionEnd")));
  tracker.observe(eventOf(prompt("first")));

  expect(host.calls).toEqual(["started first cursor", "closed first", "started first cursor"]);
});

test("two sessions stay apart", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(prompt("second", "/Users/someone/notch")));
  tracker.observe(eventOf(hookBody("second", "stop", { status: "completed" })));

  expect(host.calls).toEqual(["started first cursor", "started second cursor", "completed second"]);
  expect(host.work).toContain("second titled notch");
});

test("a folder that is the home folder, or none, gives no title", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first", homedir())));
  tracker.observe(eventOf(hookBody("second", "beforeSubmitPrompt")));

  expect(host.calls).toEqual(["started first cursor", "started second cursor"]);
  expect(host.work).toEqual([]);
});

test("a folder whose name hides or reorders text is shown with its characters escaped", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first", "/Users/someone/evil‮yrt\nname")));

  expect(host.work[0]).toBe("first titled evil\\u202eyrt\\nname");
});

test("a stop without a status, or with one it does not know, is done", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(hookBody("first", "stop")));
  tracker.observe(eventOf(prompt("second")));
  tracker.observe(eventOf(hookBody("second", "stop", { status: "something" })));

  expect(host.calls).toEqual([
    "started first cursor",
    "completed first",
    "started second cursor",
    "completed second",
  ]);
});

test("past sixty-four sessions the one heard from least recently closes, so the host never stops it", () => {
  const { host, tracker } = scene();

  for (let index = 0; index < 64; index += 1) {
    tracker.observe(eventOf(prompt(`session-${index}`)));
  }
  tracker.observe(eventOf(hookBody("session-0", "stop", { status: "completed" })));
  tracker.observe(eventOf(prompt("session-64")));
  tracker.observe(eventOf(prompt("session-65")));

  expect(host.calls.filter((call) => call.startsWith("closed"))).toEqual([
    "closed session-1",
    "closed session-2",
  ]);
  expect(host.calls.filter((call) => call.startsWith("started"))).toHaveLength(66);
});

test("a tool that ends after the turn stopped leaves the session done", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "preToolUse", "Shell")));
  tracker.observe(eventOf(hookBody("first", "stop", { status: "aborted" })));
  tracker.observe(eventOf(tool("first", "postToolUseFailure", "Shell")));

  expect(host.calls).toEqual(["started first cursor", "completed first"]);
});

test("a tool after the turn stopped, with no prompt, works again with the steps started again", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "preToolUse", "Read")));
  tracker.observe(eventOf(tool("first", "postToolUse", "Read")));
  tracker.observe(eventOf(hookBody("first", "stop", { status: "completed" })));
  tracker.observe(eventOf(tool("first", "preToolUse", "Shell")));

  expect(host.calls).toEqual(["started first cursor", "completed first", "working first"]);
  expect(host.work.at(-2)).toBe("first plans Running a command:in_progress");
});

test("a step that still runs is kept when fifty later ones push the list past its limit", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "preToolUse", "Task")));
  for (let index = 0; index < 60; index += 1) {
    tracker.observe(eventOf(tool("first", "preToolUse", "Read")));
    tracker.observe(eventOf(tool("first", "postToolUse", "Read")));
  }

  const plan = host.work.filter((line) => line.includes(" plans ")).at(-1) ?? "";
  expect(plan.match(/:(in_progress|completed)/g)).toHaveLength(50);
  expect(plan).toContain("Running a subagent:in_progress");
  expect(host.work.filter((line) => line.includes(" runs "))).toEqual(["first runs 1"]);
});

test("a session is placed in the terminal the hook of its prompt found", () => {
  const { host, tracker } = scene();
  const terminal = { device: "/dev/ttys004", program: "Apple_Terminal" };

  tracker.observe(eventOf(prompt("first"), 4821, terminal));
  tracker.observe(eventOf(prompt("first"), 4821, { ...terminal }));
  tracker.observe(eventOf(tool("first", "preToolUse", "Shell"), 4821));

  expect(host.places).toEqual(["first in Apple_Terminal /dev/ttys004"]);
});
