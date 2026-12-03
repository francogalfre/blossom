import { expect, test } from "bun:test";
import { homedir } from "node:os";
import { SessionTracker } from "../source/session/tracker.ts";
import { eventOf, hookBody } from "./body.ts";
import { RecordingHost } from "./host.ts";

function scene(): { host: RecordingHost; tracker: SessionTracker } {
  const host = new RecordingHost();
  return { host, tracker: new SessionTracker(host, "antigravity", () => true) };
}

function invocation(
  sessionIdentifier: string,
  folder = "/Users/someone/blossom",
  lastUserInput = "Fix the failing unit test\nwith the whole log pasted below",
): object {
  return hookBody(sessionIdentifier, "PreInvocation", {
    cwd: folder,
    workspacePaths: [folder],
    lastUserInput,
    invocationNum: 0,
    initialNumSteps: 0,
  });
}

function tool(
  sessionIdentifier: string,
  eventName: string,
  toolName: string,
  fields: Record<string, unknown> = {},
  identifier = `${toolName}-call`,
): object {
  const { args, ...rest } = fields;
  return hookBody(sessionIdentifier, eventName, {
    toolCall: { id: identifier, name: toolName, args: args ?? {} },
    stepIdx: 1,
    ...rest,
  });
}

function stop(sessionIdentifier: string, terminationReason = "NO_TOOL_CALL"): object {
  return hookBody(sessionIdentifier, "Stop", {
    executionNum: 0,
    terminationReason,
    error: "",
    fullyIdle: true,
    continuationActive: false,
  });
}

test("the first invocation starts the session, named after its prompt and its folder, working", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(invocation("first")));

  expect(host.calls).toEqual(["started first antigravity"]);
  expect(host.work).toEqual(["first titled Fix the failing unit test of blossom"]);
});

test("a turn goes from working to done, with its tool as the activity and a step", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(invocation("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "run_command")));
  tracker.observe(eventOf(tool("first", "PostToolUse", "run_command")));
  tracker.observe(eventOf(invocation("first")));
  tracker.observe(eventOf(stop("first")));

  expect(host.calls).toEqual(["started first antigravity", "completed first"]);
  expect(host.work).toEqual([
    "first titled Fix the failing unit test of blossom",
    "first plans Running a command:in_progress",
    'first does "Running a command"',
    "first plans Running a command:completed",
    'first does ""',
  ]);
});

test("the title is the prompt of the first invocation and stays", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(invocation("first")));
  tracker.observe(eventOf(stop("first")));
  tracker.observe(eventOf(invocation("first", "/Users/someone/blossom", "Now the second thing")));

  expect(host.work.filter((line) => line.includes(" titled "))).toEqual([
    "first titled Fix the failing unit test of blossom",
  ]);
});

test("a turn that ends with a step still running shows it failed", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(invocation("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "read_file")));
  tracker.observe(eventOf(stop("first", "USER_CANCELED")));

  expect(host.calls).toEqual(["started first antigravity", "completed first"]);
  expect(host.work.at(-1)).toBe("first plans Reading a file:failed");
});

test("a loop that stops on an error fails the turn, and the next invocation works again", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(invocation("first")));
  tracker.observe(eventOf(stop("first", "ERROR")));
  tracker.observe(eventOf(invocation("first")));
  tracker.observe(eventOf(stop("first")));

  expect(host.calls).toEqual([
    "started first antigravity",
    "failed first",
    "working first",
    "completed first",
  ]);
});

test("a tool that ends with an error ends its step failed, and its call is ended by its identifier", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(invocation("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "run_command", {}, "one")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "run_command", {}, "two")));
  tracker.observe(
    eventOf(tool("first", "PostToolUse", "run_command", { error: "exit status 1" }, "two")),
  );

  expect(host.work.at(-1)).toBe(
    "first plans Running a command:in_progress Running a command:failed",
  );
});

test("a call without an identifier ends the oldest running call of its tool", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(invocation("first")));
  tracker.observe(eventOf(hookBody("first", "PreToolUse", { toolCall: { name: "read_file" } })));
  tracker.observe(eventOf(hookBody("first", "PreToolUse", { toolCall: { name: "read_file" } })));
  tracker.observe(eventOf(hookBody("first", "PostToolUse", { toolCall: { name: "read_file" } })));

  expect(host.work.at(-1)).toBe("first plans Reading a file:completed Reading a file:in_progress");
});

test("the tool in use is the one that started last and still runs", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(invocation("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "read_file")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "search_web")));
  tracker.observe(eventOf(tool("first", "PostToolUse", "search_web")));

  expect(host.work.filter((line) => line.includes(" does "))).toEqual([
    'first does "Reading a file"',
    'first does "Searching the web"',
    'first does "Reading a file"',
  ]);
});

test("the next invocation after a turn starts the steps again", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(invocation("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "run_command")));
  tracker.observe(eventOf(tool("first", "PostToolUse", "run_command")));
  tracker.observe(eventOf(stop("first")));
  tracker.observe(eventOf(invocation("first")));

  expect(host.calls).toEqual(["started first antigravity", "completed first", "working first"]);
  expect(host.work.at(-1)).toBe("first plans");
});

test("a question needs you until it is answered", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(invocation("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "ask_question")));
  tracker.observe(eventOf(tool("first", "PostToolUse", "ask_question")));
  tracker.observe(eventOf(stop("first")));

  expect(host.calls).toEqual([
    "started first antigravity",
    "requires_action first",
    "working first",
    "completed first",
  ]);
  expect(host.work).toContain("first plans Asking a question:completed");
});

test("the tool in use comes back when the session works again after a question", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(invocation("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "read_file")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "ask_question")));
  tracker.observe(eventOf(tool("first", "PostToolUse", "ask_question")));

  expect(host.work.slice(-2)).toEqual([
    "first plans Reading a file:in_progress Asking a question:completed",
    'first does "Reading a file"',
  ]);
});

test("no event but an invocation starts a session, so other events of a session it never saw change nothing", () => {
  const { host, tracker } = scene();

  for (const body of [
    tool("unknown", "PreToolUse", "run_command"),
    tool("unknown", "PostToolUse", "run_command"),
    tool("unknown", "PreToolUse", "ask_question"),
    stop("unknown"),
    hookBody("unknown", "SessionStart", { cwd: "/Users/someone/blossom" }),
    hookBody("unknown", "PostInvocation", { invocationNum: 0 }),
  ]) {
    tracker.observe(eventOf(body));
  }

  expect(host.calls).toEqual([]);
  expect(host.work).toEqual([]);
});

test("two sessions stay apart", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(invocation("first")));
  tracker.observe(eventOf(invocation("second", "/Users/someone/notch")));
  tracker.observe(eventOf(stop("second")));

  expect(host.calls).toEqual([
    "started first antigravity",
    "started second antigravity",
    "completed second",
  ]);
  expect(host.work).toContain("second titled Fix the failing unit test of notch");
});

test("a folder that is the home folder, or none, gives the prompt alone, and no prompt no title", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(invocation("first", homedir())));
  tracker.observe(eventOf(hookBody("second", "PreInvocation")));
  tracker.observe(eventOf(invocation("third", "", "/compact")));

  expect(host.calls).toEqual([
    "started first antigravity",
    "started second antigravity",
    "started third antigravity",
  ]);
  expect(host.work).toEqual(["first titled Fix the failing unit test of undefined"]);
});

test("a command is said by its summary and a file by its name, never by what they hold", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(invocation("first")));
  tracker.observe(
    eventOf(
      tool("first", "PreToolUse", "run_command", {
        args: { CommandLine: "rm -rf secret", toolSummary: "Clean the build" },
      }),
    ),
  );
  tracker.observe(
    eventOf(
      tool("first", "PreToolUse", "write_file", {
        args: { Path: "/a/b/reducer.rs", Content: "secret" },
      }),
    ),
  );
  tracker.observe(
    eventOf(tool("first", "PreToolUse", "run_command", { args: { CommandLine: "secret" } })),
  );
  tracker.observe(
    eventOf(
      tool("first", "PreToolUse", "call_mcp_tool", {
        args: { ServerName: "linear", ToolName: "create_issue", Arguments: { title: "secret" } },
      }),
    ),
  );
  tracker.observe(eventOf(tool("first", "PreToolUse", "browser_click")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "mcp_linear_list_issues")));

  expect(host.work.filter((line) => line.includes(" plans ")).at(-1)).toBe(
    "first plans Clean the build:in_progress Write reducer.rs:in_progress Running a command:in_progress Using linear:in_progress Using the browser:in_progress Using mcp_linear_list_issues:in_progress",
  );
  expect(host.work.join(" ")).not.toContain("secret");
});

test("past sixty-four sessions the one heard from least recently closes, so the host never stops it", () => {
  const { host, tracker } = scene();

  for (let index = 0; index < 64; index += 1) {
    tracker.observe(eventOf(invocation(`session-${index}`)));
  }
  tracker.observe(eventOf(stop("session-0")));
  tracker.observe(eventOf(invocation("session-64")));
  tracker.observe(eventOf(invocation("session-65")));

  expect(host.calls.filter((call) => call.startsWith("closed"))).toEqual([
    "closed session-1",
    "closed session-2",
  ]);
  expect(host.calls.filter((call) => call.startsWith("started"))).toHaveLength(66);
});

test("a tool that ends after the turn stopped leaves the session done", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(invocation("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "run_command")));
  tracker.observe(eventOf(stop("first")));
  tracker.observe(eventOf(tool("first", "PostToolUse", "run_command")));

  expect(host.calls).toEqual(["started first antigravity", "completed first"]);
});

test("a step that still runs is kept when fifty later ones push the list past its limit", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(invocation("first")));
  tracker.observe(eventOf(tool("first", "PreToolUse", "invoke_subagent")));
  for (let index = 0; index < 60; index += 1) {
    tracker.observe(eventOf(tool("first", "PreToolUse", "read_file", {}, `read-${index}`)));
    tracker.observe(eventOf(tool("first", "PostToolUse", "read_file", {}, `read-${index}`)));
  }

  const plan = host.work.filter((line) => line.includes(" plans ")).at(-1) ?? "";
  expect(plan.match(/:(in_progress|completed)/g)).toHaveLength(50);
  expect(plan).toContain("Running a subagent:in_progress");
});

test("the terminal the start of a conversation found places its session once the session starts", () => {
  const { host, tracker } = scene();
  const terminal = { device: "/dev/ttys004", program: "Apple_Terminal" };

  tracker.observe(eventOf(hookBody("first", "SessionStart"), 4821, terminal));
  tracker.observe(eventOf(hookBody("second", "SessionStart"), 4822));

  expect(host.calls).toEqual([]);
  expect(host.places).toEqual([]);

  tracker.observe(eventOf(invocation("first"), 4821));
  tracker.observe(eventOf(tool("first", "PreToolUse", "run_command"), 4821));
  tracker.observe(eventOf(invocation("second"), 4822));

  expect(host.places).toEqual(["first in Apple_Terminal /dev/ttys004"]);
});

test("a terminal waits for at most as many conversations as the adapter keeps sessions", () => {
  const { host, tracker } = scene();
  const terminal = { device: "/dev/ttys004", program: "Apple_Terminal" };

  for (let index = 0; index <= 64; index += 1) {
    tracker.observe(eventOf(hookBody(`waiting-${index}`, "SessionStart"), 4821, terminal));
  }
  tracker.observe(eventOf(invocation("waiting-0"), 4821));
  tracker.observe(eventOf(invocation("waiting-64"), 4821));

  expect(host.places).toEqual(["waiting-64 in Apple_Terminal /dev/ttys004"]);
});
