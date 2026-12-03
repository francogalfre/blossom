import { expect, test } from "bun:test";
import { homedir } from "node:os";
import { SessionTracker } from "../source/session/tracker.ts";
import { eventOf, hookBody } from "./body.ts";
import { RecordingHost } from "./host.ts";

function scene(): { host: RecordingHost; tracker: SessionTracker } {
  const host = new RecordingHost();
  return { host, tracker: new SessionTracker(host, "copilot", () => true) };
}

function prompt(sessionIdentifier: string, folder = "/Users/someone/blossom"): object {
  return hookBody(sessionIdentifier, "userPromptSubmitted", {
    cwd: folder,
    prompt: "Fix the flaky notch tests\nwith the whole log pasted below",
  });
}

function tool(
  sessionIdentifier: string,
  eventName: string,
  toolName: string,
  fields: Record<string, unknown> = {},
): object {
  return hookBody(sessionIdentifier, eventName, { toolName, toolArgs: {}, ...fields });
}

function stop(sessionIdentifier: string): object {
  return hookBody(sessionIdentifier, "agentStop", { stopReason: "end_turn" });
}

function notification(sessionIdentifier: string, notificationType: string): object {
  return hookBody(sessionIdentifier, "notification", {
    hook_event_name: "Notification",
    message: "Copilot needs your permission",
    notification_type: notificationType,
  });
}

function subagent(sessionIdentifier: string, eventName: string): object {
  return hookBody(sessionIdentifier, eventName, { agentName: "explore", agentId: "agent-1" });
}

test("a prompt starts the session, named after its first line and its folder, working", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));

  expect(host.calls).toEqual(["started first copilot"]);
  expect(host.work).toEqual(["first titled Fix the flaky notch tests of blossom"]);
});

test("a turn goes from working to done, with its tool as the activity and a step", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "preToolUse", "bash")));
  tracker.observe(eventOf(tool("first", "postToolUse", "bash")));
  tracker.observe(eventOf(stop("first")));

  expect(host.calls).toEqual(["started first copilot", "completed first"]);
  expect(host.work).toEqual([
    "first titled Fix the flaky notch tests of blossom",
    "first plans Running a command:in_progress",
    'first does "Running a command"',
    "first plans Running a command:completed",
    'first does ""',
  ]);
});

test("a turn that ends with a step still running shows it failed", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "preToolUse", "view")));
  tracker.observe(eventOf(stop("first")));

  expect(host.calls).toEqual(["started first copilot", "completed first"]);
  expect(host.work.at(-1)).toBe("first plans Reading a file:failed");
});

test("a failed tool ends its step failed, and a second call of a tool ends the oldest first", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "preToolUse", "bash")));
  tracker.observe(eventOf(tool("first", "preToolUse", "bash")));
  tracker.observe(eventOf(tool("first", "postToolUseFailure", "bash", { error: "denied" })));

  expect(host.work.at(-1)).toBe(
    "first plans Running a command:failed Running a command:in_progress",
  );
});

test("the tool in use is the one that started last and still runs", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "preToolUse", "view")));
  tracker.observe(eventOf(tool("first", "preToolUse", "grep")));
  tracker.observe(eventOf(tool("first", "postToolUse", "grep")));

  expect(host.work.filter((line) => line.includes(" does "))).toEqual([
    'first does "Reading a file"',
    'first does "Searching the code"',
    'first does "Reading a file"',
  ]);
});

test("the next prompt after a turn starts the steps again", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "preToolUse", "bash")));
  tracker.observe(eventOf(tool("first", "postToolUse", "bash")));
  tracker.observe(eventOf(stop("first")));
  tracker.observe(eventOf(prompt("first")));

  expect(host.calls).toEqual(["started first copilot", "completed first", "working first"]);
  expect(host.work.at(-1)).toBe("first plans");
});

test("a permission prompt or a question needs you until the next event of the session", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "preToolUse", "bash")));
  tracker.observe(eventOf(notification("first", "permission_prompt")));
  tracker.observe(eventOf(tool("first", "postToolUse", "bash")));
  tracker.observe(eventOf(tool("first", "preToolUse", "ask_user")));
  tracker.observe(eventOf(notification("first", "elicitation_dialog")));
  tracker.observe(eventOf(tool("first", "postToolUse", "ask_user")));
  tracker.observe(eventOf(stop("first")));

  expect(host.calls).toEqual([
    "started first copilot",
    "requires_action first",
    "working first",
    "requires_action first",
    "working first",
    "completed first",
  ]);
});

test("the tool in use comes back when the session works again after it needed you", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "preToolUse", "view")));
  tracker.observe(eventOf(tool("first", "preToolUse", "bash")));
  tracker.observe(eventOf(notification("first", "permission_prompt")));
  tracker.observe(eventOf(tool("first", "postToolUse", "bash")));

  expect(host.work.slice(-2)).toEqual([
    "first plans Reading a file:in_progress Running a command:completed",
    'first does "Reading a file"',
  ]);
});

test("other notifications, or one after the turn ended, change nothing", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(notification("first", "agent_idle")));
  tracker.observe(eventOf(hookBody("first", "notification", { message: "no type" })));
  tracker.observe(eventOf(stop("first")));
  tracker.observe(eventOf(notification("first", "permission_prompt")));

  expect(host.calls).toEqual(["started first copilot", "completed first"]);
});

test("subagents count from their start to their stop, and stop counting when the turn ends", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(subagent("first", "subagentStart")));
  tracker.observe(eventOf(subagent("first", "subagentStart")));
  tracker.observe(eventOf(subagent("first", "subagentStop")));
  tracker.observe(eventOf(stop("first")));
  tracker.observe(eventOf(subagent("first", "subagentStop")));
  tracker.observe(eventOf(subagent("first", "subagentStart")));

  expect(host.work.filter((line) => line.includes(" runs "))).toEqual([
    "first runs 1",
    "first runs 2",
    "first runs 1",
    "first runs 0",
  ]);
  expect(host.calls).toEqual(["started first copilot", "completed first"]);
});

test("the tools and the stop of a subagent are not steps of the session and end nothing", () => {
  const { host, tracker } = scene();
  const inside = { agentId: "agent-1", agentType: "explore", parentAgentId: "main" };

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "preToolUse", "task")));
  tracker.observe(eventOf(tool("first", "preToolUse", "grep", inside)));
  tracker.observe(eventOf(tool("first", "postToolUse", "grep", inside)));
  tracker.observe(eventOf(hookBody("first", "agentStop", inside)));
  tracker.observe(eventOf(hookBody("first", "errorOccurred", { ...inside, recoverable: false })));

  expect(host.calls).toEqual(["started first copilot"]);
  expect(host.work.filter((line) => line.includes(" plans "))).toEqual([
    "first plans Running a subagent:in_progress",
  ]);
});

test("an error that cannot be recovered fails the turn, and its stop keeps it failed", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "preToolUse", "bash")));
  tracker.observe(eventOf(hookBody("first", "errorOccurred", { recoverable: true })));
  tracker.observe(eventOf(hookBody("first", "errorOccurred", { recoverable: false })));
  tracker.observe(eventOf(stop("first")));
  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(stop("first")));

  expect(host.calls).toEqual([
    "started first copilot",
    "failed first",
    "working first",
    "completed first",
  ]);
  expect(host.work).toContain("first plans Running a command:failed");
});

test("an error that does not say whether it recovers changes nothing", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(hookBody("first", "errorOccurred", { error: "x" })));

  expect(host.calls).toEqual(["started first copilot"]);
});

test("no event but a prompt starts a session, so other events of a session it never saw change nothing", () => {
  const { host, tracker } = scene();

  for (const body of [
    tool("unknown", "preToolUse", "bash"),
    tool("unknown", "postToolUse", "bash"),
    notification("unknown", "permission_prompt"),
    subagent("unknown", "subagentStart"),
    stop("unknown"),
    hookBody("unknown", "errorOccurred", { recoverable: false }),
    hookBody("unknown", "sessionEnd", { reason: "complete" }),
    hookBody("unknown", "sessionStart", { source: "startup" }),
  ]) {
    tracker.observe(eventOf(body));
  }

  expect(host.calls).toEqual([]);
  expect(host.work).toEqual([]);
});

test("the end of the session closes it once, and a later prompt starts it again", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(hookBody("first", "sessionEnd", { reason: "user_exit" })));
  tracker.observe(eventOf(hookBody("first", "sessionEnd", { reason: "user_exit" })));
  tracker.observe(eventOf(prompt("first")));

  expect(host.calls).toEqual(["started first copilot", "closed first", "started first copilot"]);
});

test("two sessions stay apart", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(prompt("second", "/Users/someone/notch")));
  tracker.observe(eventOf(stop("second")));

  expect(host.calls).toEqual([
    "started first copilot",
    "started second copilot",
    "completed second",
  ]);
  expect(host.work).toContain("second titled Fix the flaky notch tests of notch");
});

test("a folder that is the home folder, or none, gives the prompt alone, and no prompt no title", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first", homedir())));
  tracker.observe(eventOf(hookBody("second", "userPromptSubmitted")));
  tracker.observe(eventOf(hookBody("third", "userPromptSubmitted", { prompt: "/model" })));

  expect(host.calls).toEqual([
    "started first copilot",
    "started second copilot",
    "started third copilot",
  ]);
  expect(host.work).toEqual(["first titled Fix the flaky notch tests of undefined"]);
});

test("a command is said by its description and a file by its name, never by what they hold", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(
    eventOf(
      tool("first", "preToolUse", "bash", {
        toolArgs: JSON.stringify({ command: "rm -rf secret", description: "Clean the build" }),
      }),
    ),
  );
  tracker.observe(
    eventOf(tool("first", "preToolUse", "edit", { toolArgs: { path: "/a/b/reducer.rs" } })),
  );
  tracker.observe(eventOf(tool("first", "preToolUse", "bash", { toolArgs: "{not json" })));

  expect(host.work.filter((line) => line.includes(" plans ")).at(-1)).toBe(
    "first plans Clean the build:in_progress Edit reducer.rs:in_progress Running a command:in_progress",
  );
  expect(host.work.join(" ")).not.toContain("secret");
});

test("a folder whose name hides or reorders text is shown with its characters escaped", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first", "/Users/someone/evil‮yrt\nname")));

  expect(host.work[0]).toBe("first titled Fix the flaky notch tests of evil\\u202eyrt\\nname");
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

test("a tool that ends after the turn stopped leaves the session done", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "preToolUse", "bash")));
  tracker.observe(eventOf(stop("first")));
  tracker.observe(eventOf(tool("first", "postToolUseFailure", "bash")));

  expect(host.calls).toEqual(["started first copilot", "completed first"]);
});

test("a tool after the turn stopped, with no prompt, works again with the steps started again", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "preToolUse", "view")));
  tracker.observe(eventOf(tool("first", "postToolUse", "view")));
  tracker.observe(eventOf(stop("first")));
  tracker.observe(eventOf(tool("first", "preToolUse", "bash")));

  expect(host.calls).toEqual(["started first copilot", "completed first", "working first"]);
  expect(host.work.at(-2)).toBe("first plans Running a command:in_progress");
});

test("a step that still runs is kept when fifty later ones push the list past its limit", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "preToolUse", "task")));
  for (let index = 0; index < 60; index += 1) {
    tracker.observe(eventOf(tool("first", "preToolUse", "view")));
    tracker.observe(eventOf(tool("first", "postToolUse", "view")));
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
  tracker.observe(eventOf(tool("first", "preToolUse", "bash"), 4821));

  expect(host.places).toEqual(["first in Apple_Terminal /dev/ttys004"]);
});
