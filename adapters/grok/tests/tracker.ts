import { expect, test } from "bun:test";
import { homedir } from "node:os";
import { SessionTracker } from "../source/session/tracker.ts";
import { eventOf, hookBody } from "./body.ts";
import { RecordingHost } from "./host.ts";

function scene(): { host: RecordingHost; tracker: SessionTracker } {
  const host = new RecordingHost();
  return { host, tracker: new SessionTracker(host, "grok", () => true) };
}

function prompt(
  sessionIdentifier: string,
  promptIdentifier = "turn-1",
  folder = "/Users/someone/blossom",
): object {
  return hookBody(sessionIdentifier, "UserPromptSubmit", {
    cwd: folder,
    promptId: promptIdentifier,
    prompt: "Fix the flaky notch tests\nwith the whole log pasted below",
  });
}

function tool(
  sessionIdentifier: string,
  eventName: string,
  call: string,
  toolName: string,
  fields: Record<string, unknown> = {},
): object {
  return hookBody(sessionIdentifier, eventName, {
    promptId: "turn-1",
    toolName,
    toolUseId: call,
    toolInput: {},
    toolInputTruncated: false,
    ...fields,
  });
}

function stop(sessionIdentifier: string, promptIdentifier = "turn-1"): object {
  return hookBody(sessionIdentifier, "Stop", {
    promptId: promptIdentifier,
    reason: "end_turn",
    stopHookActive: false,
  });
}

function notification(sessionIdentifier: string, notificationType: string): object {
  return hookBody(sessionIdentifier, "Notification", {
    notificationType,
    message: "Tool permission requested",
    level: "info",
  });
}

function subagentStart(sessionIdentifier: string, child: string): object {
  return hookBody(sessionIdentifier, "SubagentStart", {
    promptId: "turn-1",
    subagentId: child,
    subagentType: "explore",
    description: "Explore the reducer",
  });
}

function insideASubagent(
  child: string,
  eventName: string,
  fields: Record<string, unknown> = {},
): object {
  return hookBody(child, eventName, { subagentType: "explore", ...fields });
}

test("a prompt starts the session, named after its first line and its folder, working", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));

  expect(host.calls).toEqual(["started first grok"]);
  expect(host.work).toEqual(["first titled Fix the flaky notch tests of blossom"]);
});

test("a turn goes from working to done, with its tool as the activity and a step", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "call-1", "run_terminal_command")));
  tracker.observe(eventOf(tool("first", "PostToolUse", "call-1", "run_terminal_command")));
  tracker.observe(eventOf(stop("first")));

  expect(host.calls).toEqual(["started first grok", "completed first"]);
  expect(host.work).toEqual([
    "first titled Fix the flaky notch tests of blossom",
    "first plans Running a command:in_progress",
    'first does "Running a command"',
    "first plans Running a command:completed",
    'first does ""',
  ]);
});

test("a call ends by its identifier, whatever the order the calls of one tool end in", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "call-1", "read_file")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "call-2", "read_file")));
  tracker.observe(eventOf(tool("first", "PostToolUseFailure", "call-2", "read_file")));
  tracker.observe(eventOf(tool("first", "PostToolUse", "call-1", "read_file")));

  expect(host.work.filter((line) => line.includes(" plans ")).at(-1)).toBe(
    "first plans Reading a file:completed Reading a file:failed",
  );
});

test("a call the permission system denies ends its step failed", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "call-1", "run_terminal_command")));
  tracker.observe(eventOf(notification("first", "permission_prompt")));
  tracker.observe(eventOf(tool("first", "PermissionDenied", "call-1", "run_terminal_command")));

  expect(host.calls).toEqual(["started first grok", "requires_action first", "working first"]);
  expect(host.work.at(-2)).toBe("first plans Running a command:failed");
});

test("a turn that ends with a step still running shows it failed", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "call-1", "read_file")));
  tracker.observe(eventOf(stop("first")));

  expect(host.calls).toEqual(["started first grok", "completed first"]);
  expect(host.work.at(-1)).toBe("first plans Reading a file:failed");
});

test("the tool in use is the one that started last and still runs", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "call-1", "read_file")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "call-2", "grep")));
  tracker.observe(eventOf(tool("first", "PostToolUse", "call-2", "grep")));

  expect(host.work.filter((line) => line.includes(" does "))).toEqual([
    'first does "Reading a file"',
    'first does "Searching the code"',
    'first does "Reading a file"',
  ]);
});

test("the next prompt after a turn starts the steps again", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "call-1", "run_terminal_command")));
  tracker.observe(eventOf(tool("first", "PostToolUse", "call-1", "run_terminal_command")));
  tracker.observe(eventOf(stop("first")));
  tracker.observe(eventOf(prompt("first", "turn-2")));

  expect(host.calls).toEqual(["started first grok", "completed first", "working first"]);
  expect(host.work.at(-1)).toBe("first plans");
});

test("a permission prompt or a question needs you until the next event of the session", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "call-1", "run_terminal_command")));
  tracker.observe(eventOf(notification("first", "permission_prompt")));
  tracker.observe(eventOf(tool("first", "PostToolUse", "call-1", "run_terminal_command")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "call-2", "ask_user_question")));
  tracker.observe(eventOf(notification("first", "elicitation_dialog")));
  tracker.observe(eventOf(tool("first", "PostToolUse", "call-2", "ask_user_question")));
  tracker.observe(eventOf(stop("first")));

  expect(host.calls).toEqual([
    "started first grok",
    "requires_action first",
    "working first",
    "requires_action first",
    "working first",
    "completed first",
  ]);
});

test("a turn ends done when it completes or is cancelled, and failed on an error of the api", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(
    eventOf(hookBody("first", "StopFailure", { promptId: "turn-1", error: "rate_limit" })),
  );
  tracker.observe(eventOf(prompt("first", "turn-2")));
  tracker.observe(
    eventOf(
      hookBody("first", "StopCancelled", {
        promptId: "turn-2",
        reason: "user_interrupt",
        cancelledBy: "user",
      }),
    ),
  );
  tracker.observe(eventOf(prompt("first", "turn-3")));
  tracker.observe(eventOf(stop("first", "turn-3")));

  expect(host.calls).toEqual([
    "started first grok",
    "failed first",
    "working first",
    "completed first",
    "working first",
    "completed first",
  ]);
});

test("the stop of the end of the session, and other notifications, change nothing", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(hookBody("first", "Stop", { reason: "shutdown" })));
  tracker.observe(eventOf(notification("first", "task_complete")));
  tracker.observe(eventOf(hookBody("first", "Notification", { message: "no type" })));
  tracker.observe(eventOf(stop("first")));
  tracker.observe(eventOf(notification("first", "permission_prompt")));

  expect(host.calls).toEqual(["started first grok", "completed first"]);
});

test("the report of an earlier turn that arrives after the next prompt changes nothing", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first", "turn-1")));
  tracker.observe(eventOf(prompt("first", "turn-2")));
  tracker.observe(
    eventOf(hookBody("first", "StopCancelled", { promptId: "turn-1", reason: "user_interrupt" })),
  );
  tracker.observe(
    eventOf(
      hookBody("first", "StopCancelled", { promptId: "bash-mode", reason: "user_interrupt" }),
    ),
  );

  expect(host.calls).toEqual(["started first grok", "completed first"]);
});

test("an idle session settles a turn whose end was never reported, and keeps a failure", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "call-1", "run_terminal_command")));
  tracker.observe(eventOf(notification("first", "idle_prompt")));
  tracker.observe(eventOf(prompt("second")));
  tracker.observe(eventOf(hookBody("second", "StopFailure", { promptId: "turn-1" })));
  tracker.observe(eventOf(notification("second", "idle_prompt")));

  expect(host.calls).toEqual([
    "started first grok",
    "completed first",
    "started second grok",
    "failed second",
  ]);
  expect(host.work).toContain("first plans Running a command:failed");
});

test("subagents count from their start to their end, and stop counting when the turn ends", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(subagentStart("first", "child-1")));
  tracker.observe(eventOf(subagentStart("first", "child-2")));
  tracker.observe(eventOf(subagentStart("first", "child-3")));
  tracker.observe(eventOf(insideASubagent("child-1", "SubagentStop", { subagentId: "child-1" })));
  tracker.observe(eventOf(insideASubagent("child-1", "SessionEnd", { reason: "shutdown" })));
  tracker.observe(eventOf(insideASubagent("child-2", "StopFailure", { error: "unknown" })));
  tracker.observe(eventOf(stop("first")));
  tracker.observe(eventOf(insideASubagent("child-3", "SubagentStop", { subagentId: "child-3" })));
  tracker.observe(eventOf(subagentStart("first", "child-4")));

  expect(host.work.filter((line) => line.includes(" runs "))).toEqual([
    "first runs 1",
    "first runs 2",
    "first runs 3",
    "first runs 2",
    "first runs 1",
    "first runs 0",
  ]);
  expect(host.calls).toEqual(["started first grok", "completed first"]);
});

test("what happens inside a subagent is no step of the session, ends nothing and starts nothing", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "call-1", "spawn_subagent")));
  tracker.observe(eventOf(subagentStart("first", "child-1")));
  tracker.observe(eventOf(insideASubagent("child-1", "UserPromptSubmit", { prompt: "Explore" })));
  tracker.observe(
    eventOf(insideASubagent("child-1", "PreToolUse", { toolName: "grep", toolUseId: "call-2" })),
  );
  tracker.observe(eventOf(insideASubagent("child-1", "StopCancelled", { reason: "max_turns" })));
  tracker.observe(eventOf(insideASubagent("child-9", "SubagentStop", { subagentId: "child-9" })));

  expect(host.calls).toEqual(["started first grok"]);
  expect(host.work.filter((line) => line.includes(" plans "))).toEqual([
    "first plans Running a subagent:in_progress",
  ]);
});

test("no event but a prompt starts a session, so other events of a session it never saw change nothing", () => {
  const { host, tracker } = scene();

  for (const body of [
    tool("unknown", "PreToolUse", "call-1", "run_terminal_command"),
    tool("unknown", "PostToolUse", "call-1", "run_terminal_command"),
    notification("unknown", "permission_prompt"),
    notification("unknown", "idle_prompt"),
    subagentStart("unknown", "child-1"),
    stop("unknown"),
    hookBody("unknown", "StopFailure", { error: "unknown" }),
    hookBody("unknown", "SessionEnd", { reason: "shutdown" }),
    hookBody("unknown", "SessionStart", { source: "startup" }),
  ]) {
    tracker.observe(eventOf(body));
  }

  expect(host.calls).toEqual([]);
  expect(host.work).toEqual([]);
});

test("the end of the session closes it once, and a later prompt starts it again", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(hookBody("first", "SessionEnd", { reason: "shutdown" })));
  tracker.observe(eventOf(hookBody("first", "SessionEnd", { reason: "shutdown" })));
  tracker.observe(eventOf(prompt("first")));

  expect(host.calls).toEqual(["started first grok", "closed first", "started first grok"]);
});

test("two sessions stay apart", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(prompt("second", "turn-1", "/Users/someone/notch")));
  tracker.observe(eventOf(stop("second")));

  expect(host.calls).toEqual(["started first grok", "started second grok", "completed second"]);
  expect(host.work).toContain("second titled Fix the flaky notch tests of notch");
});

test("a folder that is the home folder, or none, gives the prompt alone, and no prompt no title", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first", "turn-1", homedir())));
  tracker.observe(eventOf(hookBody("second", "UserPromptSubmit", { cwd: undefined })));
  tracker.observe(eventOf(hookBody("third", "UserPromptSubmit", { prompt: "/model" })));

  expect(host.calls).toEqual(["started first grok", "started second grok", "started third grok"]);
  expect(host.work).toEqual([
    "first titled Fix the flaky notch tests of undefined",
    "third titled blossom of undefined",
  ]);
});

test("past sixty-four sessions the one heard from least recently closes, so the host never stops it", () => {
  const { host, tracker } = scene();

  for (let index = 0; index < 64; index += 1) {
    tracker.observe(eventOf(prompt(`session-${index}`)));
  }
  tracker.observe(eventOf(stop("session-0")));
  tracker.observe(eventOf(prompt("session-64")));
  tracker.observe(eventOf(prompt("session-65")));

  expect(host.calls.filter((call) => call.startsWith("closed"))).toEqual([
    "closed session-1",
    "closed session-2",
  ]);
  expect(host.calls.filter((call) => call.startsWith("started"))).toHaveLength(66);
});

test("a tool after the turn stopped, with no prompt, works again with the steps started again", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "call-1", "read_file")));
  tracker.observe(eventOf(tool("first", "PostToolUse", "call-1", "read_file")));
  tracker.observe(eventOf(stop("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "call-2", "run_terminal_command")));

  expect(host.calls).toEqual(["started first grok", "completed first", "working first"]);
  expect(host.work.at(-2)).toBe("first plans Running a command:in_progress");
});

test("a step that still runs is kept when fifty later ones push the list past its limit", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "call-subagent", "spawn_subagent")));
  for (let index = 0; index < 60; index += 1) {
    tracker.observe(eventOf(tool("first", "PreToolUse", `call-${index}`, "read_file")));
    tracker.observe(eventOf(tool("first", "PostToolUse", `call-${index}`, "read_file")));
  }

  const plan = host.work.filter((line) => line.includes(" plans ")).at(-1) ?? "";
  expect(plan.match(/:(in_progress|completed)/g)).toHaveLength(50);
  expect(plan).toContain("Running a subagent:in_progress");
});

test("a session is placed in the terminal the hook of its prompt found", () => {
  const { host, tracker } = scene();
  const terminal = { device: "/dev/ttys004", program: "Apple_Terminal" };

  tracker.observe(eventOf(prompt("first"), 4821, terminal));
  tracker.observe(eventOf(prompt("first"), 4821, { ...terminal }));
  tracker.observe(eventOf(tool("first", "PreToolUse", "call-1", "bash"), 4821));

  expect(host.places).toEqual(["first in Apple_Terminal /dev/ttys004"]);
});
