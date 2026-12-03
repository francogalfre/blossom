import { expect, test } from "bun:test";
import { homedir } from "node:os";
import { SessionTracker } from "../source/session/tracker.ts";
import { eventOf, hook } from "./body.ts";
import { RecordingHost } from "./host.ts";

function scene(): { host: RecordingHost; tracker: SessionTracker } {
  const host = new RecordingHost();
  return { host, tracker: new SessionTracker(host, "kiro", () => true) };
}

function prompt(sessionIdentifier: string, folder = "/Users/someone/blossom"): object {
  return hook(sessionIdentifier, "UserPromptSubmit", {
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
  return hook(sessionIdentifier, eventName, { tool_name: toolName, tool_input: {}, ...fields });
}

function stop(sessionIdentifier: string): object {
  return hook(sessionIdentifier, "Stop");
}

test("a prompt starts the session, named after its first line and its folder, working", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));

  expect(host.calls).toEqual(["started first kiro"]);
  expect(host.work).toEqual(["first titled Fix the flaky notch tests of blossom"]);
});

test("a turn goes from working to done, with its tool as the activity and a step", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "execute_bash")));
  tracker.observe(
    eventOf(tool("first", "PostToolUse", "execute_bash", { tool_response: { success: true } })),
  );
  tracker.observe(eventOf(stop("first")));

  expect(host.calls).toEqual(["started first kiro", "completed first"]);
  expect(host.work).toEqual([
    "first titled Fix the flaky notch tests of blossom",
    "first plans Running a command:in_progress",
    'first does "Running a command"',
    "first plans Running a command:completed",
    'first does ""',
  ]);
});

test("a tool that did not succeed ends its step failed, and the oldest call of a tool ends first", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "execute_bash")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "execute_bash")));
  tracker.observe(
    eventOf(tool("first", "PostToolUse", "execute_bash", { tool_response: { success: false } })),
  );

  expect(host.work.at(-1)).toBe(
    "first plans Running a command:failed Running a command:in_progress",
  );
});

test("a turn that ends with a step still running shows it failed", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(
    eventOf(tool("first", "PreToolUse", "read_file", { tool_input: { path: "/a/notes.md" } })),
  );
  tracker.observe(eventOf(stop("first")));

  expect(host.calls).toEqual(["started first kiro", "completed first"]);
  expect(host.work.at(-1)).toBe("first plans Read notes.md:failed");
});

test("the tool in use is the one that started last and still runs", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "read_file")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "grep_search")));
  tracker.observe(eventOf(tool("first", "PostToolUse", "grep_search")));

  expect(host.work.filter((line) => line.includes(" does "))).toEqual([
    'first does "Reading a file"',
    'first does "Searching the code"',
    'first does "Reading a file"',
  ]);
});

test("the next prompt after a turn starts the steps again", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "execute_bash")));
  tracker.observe(eventOf(tool("first", "PostToolUse", "execute_bash")));
  tracker.observe(eventOf(stop("first")));
  tracker.observe(eventOf(prompt("first")));

  expect(host.calls).toEqual(["started first kiro", "completed first", "working first"]);
  expect(host.work.at(-1)).toBe("first plans");
});

test("subagents count while the calls that dispatch them run, and stop counting when the turn ends", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "invoke_sub_agent")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "invoke_sub_agent")));
  tracker.observe(eventOf(tool("first", "PostToolUse", "invoke_sub_agent")));
  tracker.observe(eventOf(hook("first", "SubagentStop", { agent_name: "code-reviewer" })));
  tracker.observe(eventOf(stop("first")));

  expect(host.work.filter((line) => line.includes(" runs "))).toEqual([
    "first runs 1",
    "first runs 2",
    "first runs 1",
    "first runs 0",
  ]);
  expect(host.calls).toEqual(["started first kiro", "completed first"]);
});

test("only a prompt or a permission starts a session, so other events of one it never saw change nothing", () => {
  const { host, tracker } = scene();

  for (const payload of [
    tool("unknown", "PreToolUse", "execute_bash"),
    tool("unknown", "PostToolUse", "execute_bash"),
    stop("unknown"),
    hook("unknown", "SessionStart"),
    hook("unknown", "SessionEnd"),
    hook("unknown", "SubagentStop", { agent_id: "run-1" }),
    hook("unknown", "PostCompact", { summary: "short" }),
  ]) {
    tracker.observe(eventOf(payload));
  }

  expect(host.calls).toEqual([]);
  expect(host.work).toEqual([]);
});

test("the end of the session closes it once, and a later prompt starts it again", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(hook("first", "SessionEnd")));
  tracker.observe(eventOf(hook("first", "SessionEnd")));
  tracker.observe(eventOf(prompt("first")));

  expect(host.calls).toEqual(["started first kiro", "closed first", "started first kiro"]);
});

test("two sessions stay apart", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(prompt("second", "/Users/someone/notch")));
  tracker.observe(eventOf(stop("second")));

  expect(host.calls).toEqual(["started first kiro", "started second kiro", "completed second"]);
  expect(host.work).toContain("second titled Fix the flaky notch tests of notch");
});

test("a folder that is the home folder, or none, gives the prompt alone, and no prompt no title", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first", homedir())));
  tracker.observe(eventOf(hook("second", "UserPromptSubmit", { cwd: undefined })));
  tracker.observe(eventOf(hook("third", "UserPromptSubmit", { cwd: undefined, prompt: "/model" })));

  expect(host.calls).toEqual(["started first kiro", "started second kiro", "started third kiro"]);
  expect(host.work).toEqual(["first titled Fix the flaky notch tests of undefined"]);
});

test("a command is said in plain words and a file by its name, never by what they hold", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(
    eventOf(tool("first", "PreToolUse", "execute_bash", { tool_input: { command: "rm secret" } })),
  );
  tracker.observe(
    eventOf(
      tool("first", "PreToolUse", "fs_write", {
        tool_input: { path: "/a/b/reducer.rs", content: "secret" },
      }),
    ),
  );

  expect(host.work.filter((line) => line.includes(" plans ")).at(-1)).toBe(
    "first plans Running a command:in_progress Write reducer.rs:in_progress",
  );
  expect(host.work.join(" ")).not.toContain("secret");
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
  tracker.observe(eventOf(tool("first", "PreToolUse", "execute_bash")));
  tracker.observe(eventOf(stop("first")));
  tracker.observe(eventOf(tool("first", "PostToolUse", "execute_bash")));

  expect(host.calls).toEqual(["started first kiro", "completed first"]);
});

test("a tool after the turn stopped, with no prompt, works again with the steps started again", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "read_file")));
  tracker.observe(eventOf(tool("first", "PostToolUse", "read_file")));
  tracker.observe(eventOf(stop("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "execute_bash")));

  expect(host.calls).toEqual(["started first kiro", "completed first", "working first"]);
  expect(host.work.at(-2)).toBe("first plans Running a command:in_progress");
});

test("a step that still runs is kept when fifty later ones push the list past its limit", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "invoke_sub_agent")));
  for (let index = 0; index < 60; index += 1) {
    tracker.observe(eventOf(tool("first", "PreToolUse", "read_file")));
    tracker.observe(eventOf(tool("first", "PostToolUse", "read_file")));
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
  tracker.observe(eventOf(tool("first", "PreToolUse", "execute_bash"), 4821));

  expect(host.places).toEqual(["first in Apple_Terminal /dev/ttys004"]);
});
