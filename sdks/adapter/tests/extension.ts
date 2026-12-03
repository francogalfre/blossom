import { expect, test } from "bun:test";
import type { ExtensionEvent } from "../source/extension/event.ts";
import { readExtensionEvent } from "../source/extension/payload.ts";
import type { ExtensionTools } from "../source/extension/tools.ts";
import { ExtensionSessionTracker } from "../source/extension/tracker.ts";
import type { Host } from "../source/host.ts";
import type { PermissionOutcome, PermissionRequest } from "../source/protocol/permission.ts";
import type { PlanEntry, SessionStatus, SessionTerminal } from "../source/protocol/session.ts";

const tools: ExtensionTools = {
  commonNames: new Map([["find", "glob"]]),
  files: new Map([["read", "Read"]]),
  asking: new Set(["ask"]),
};

class RecordingHost {
  readonly calls: string[] = [];
  readonly requests: PermissionRequest[] = [];
  answer: (request: PermissionRequest, withdrawal: AbortSignal) => Promise<PermissionOutcome> =
    () => Promise.resolve({ outcome: "cancelled" });

  startSession(session: { sessionId: string }): void {
    this.calls.push(`started ${session.sessionId}`);
  }

  updateSession(sessionIdentifier: string, status: SessionStatus): void {
    this.calls.push(`${status} ${sessionIdentifier}`);
  }

  nameSession(sessionIdentifier: string, title?: string): void {
    this.calls.push(`${sessionIdentifier} titled ${title}`);
  }

  placeSession(sessionIdentifier: string, terminal: SessionTerminal): void {
    this.calls.push(`${sessionIdentifier} in ${terminal.program} ${terminal.device}`);
  }

  reportActivity(sessionIdentifier: string, activity: string): void {
    this.calls.push(`${sessionIdentifier} does ${activity}`);
  }

  reportPlan(sessionIdentifier: string, entries: PlanEntry[]): void {
    const steps = entries.map((entry) => `${entry.content}:${entry.status}`).join(", ");
    this.calls.push(`${sessionIdentifier} plans ${steps}`.trimEnd());
  }

  reportContext(): void {}

  closeSession(sessionIdentifier: string): void {
    this.calls.push(`closed ${sessionIdentifier}`);
  }

  requestPermission(
    request: PermissionRequest,
    withdrawal: AbortSignal,
  ): Promise<PermissionOutcome> {
    this.requests.push(request);
    this.calls.push(`requested ${request.sessionId}`);
    return this.answer(request, withdrawal);
  }
}

function scene(): { host: RecordingHost; tracker: ExtensionSessionTracker; alive: Set<number> } {
  const host = new RecordingHost();
  const alive = new Set([41, 42]);
  const tracker = new ExtensionSessionTracker(host as unknown as Host, "pi", tools, (process) =>
    alive.has(process),
  );
  return { host, tracker, alive };
}

function event(name: string, fields: Record<string, unknown> = {}): ExtensionEvent {
  const read = readExtensionEvent(
    { event: name, session: "first", ...fields },
    41,
    () => undefined,
  );
  if (read === undefined) {
    throw new Error(`${name} was not read`);
  }
  return read;
}

test("the reader keeps the fields it knows within their limits and refuses the rest", () => {
  const read = readExtensionEvent(
    {
      event: "tool_execution_start",
      session: "first",
      folder: "/Users/someone/blossom",
      call: "call-1",
      tool: "read",
      path: "/Users/someone/blossom/source/main.ts",
      output: "never kept",
    },
    41,
    () => undefined,
  );

  expect(read).toMatchObject({
    name: "tool_execution_start",
    sessionIdentifier: "first",
    processIdentifier: 41,
    folder: "/Users/someone/blossom",
    callIdentifier: "call-1",
    toolName: "read",
    path: "/Users/someone/blossom/source/main.ts",
  });
  expect(Object.keys(read ?? {})).not.toContain("output");
  expect(readExtensionEvent({ event: "tool_result", session: "first" }, 41)).toBeUndefined();
  expect(readExtensionEvent({ event: "input" }, 41)).toBeUndefined();
  expect(readExtensionEvent({ event: "input", session: "x".repeat(129) }, 41)).toBeUndefined();
  expect(readExtensionEvent("input", 41)).toBeUndefined();
  expect(event("input", { tool: "t".repeat(129) }).toolName).toBeUndefined();
});

test("the title is the first line of the prompt, and a command to the agent titles nothing", () => {
  expect(
    event("input", { prompt: "Fix the flaky notch tests\nwith the log below" }).promptTitle,
  ).toBe("Fix the flaky notch tests");
  expect(event("input", { prompt: "/reload" }).promptTitle).toBeUndefined();
});

test("the terminal a module sends passes the checks of a hook and gets its device from the process", () => {
  const asked: number[] = [];
  const read = readExtensionEvent(
    {
      event: "input",
      session: "first",
      terminal: {
        variables: {
          TERM_PROGRAM: "iTerm.app",
          ITERM_SESSION_ID: "w0t0p0:8C3B6F7A-0D4F-4C9B-9E0B-6F3F1C2D3E4F",
          TMUX: "/private/tmp/tmux-501/default,123,0",
          TMUX_PANE: "%3\r\nBlossom-Terminal-Device: ttys999",
          KITTY_LISTEN_ON: "unix:../../elsewhere",
          HOME: "/Users/someone",
        },
        processes: [41, 40, "39", -1],
      },
    },
    41,
    (process) => {
      asked.push(process);
      return "ttys004";
    },
  );

  expect(asked).toEqual([41]);
  expect(read?.terminal).toEqual({
    device: "/dev/ttys004",
    processes: [41, 40],
    program: "iTerm.app",
    itermSession: "w0t0p0:8C3B6F7A-0D4F-4C9B-9E0B-6F3F1C2D3E4F",
    tmuxSocket: "/private/tmp/tmux-501/default",
  });
  expect(
    readExtensionEvent(
      { event: "input", session: "first", terminal: { variables: {}, processes: [] } },
      41,
      () => "??",
    )?.terminal,
  ).toBeUndefined();
});

test("a turn starts with a prompt, shows its tools as steps and ends when the agent settles", () => {
  const { host, tracker } = scene();

  tracker.observe(event("tool_execution_start", { call: "early", tool: "read" }));
  tracker.observe(event("input", { prompt: "Fix the flaky notch tests", folder: "/tmp/notch" }));
  tracker.observe(event("agent_start"));
  tracker.observe(event("tool_execution_start", { call: "1", tool: "read", path: "/a/b/main.ts" }));
  tracker.observe(event("tool_execution_start", { call: "2", tool: "bash" }));
  tracker.observe(event("tool_execution_end", { call: "1", tool: "read" }));
  tracker.observe(event("tool_execution_end", { call: "2", tool: "bash", failed: true }));
  tracker.observe(event("tool_execution_start", { call: "3", tool: "find" }));
  tracker.observe(event("agent_settled"));

  expect(host.calls).toEqual([
    "started first",
    "first titled Fix the flaky notch tests",
    "first plans Read main.ts:in_progress",
    "first does Read main.ts",
    "first plans Read main.ts:in_progress, Running a command:in_progress",
    "first does Running a command",
    "first plans Read main.ts:completed, Running a command:in_progress",
    "first plans Read main.ts:completed, Running a command:failed",
    "first does ",
    "first plans Read main.ts:completed, Running a command:failed, Finding files:in_progress",
    "first does Finding files",
    "completed first",
    "first plans Read main.ts:completed, Running a command:failed, Finding files:failed",
  ]);
});

test("the session needs you while a dialog, an approval or a question waits, and not after", () => {
  const { host, tracker } = scene();
  tracker.observe(event("input", { prompt: "Go" }));

  tracker.observe(event("ui_prompt_start"));
  tracker.observe(event("tool_approval_requested", { call: "1", tool: "bash" }));
  tracker.observe(event("ui_prompt_end"));
  tracker.observe(event("tool_approval_resolved", { call: "1", tool: "bash" }));
  tracker.observe(event("tool_execution_start", { call: "2", tool: "ask" }));
  tracker.observe(event("tool_execution_end", { call: "2", tool: "ask" }));
  tracker.observe(event("agent_end", { continues: true }));
  tracker.observe(event("ui_prompt_start"));
  tracker.observe(event("agent_end"));

  expect(
    host.calls.filter((call) => !call.includes(" plans ") && !call.includes(" does ")),
  ).toEqual([
    "started first",
    "first titled Go",
    "requires_action first",
    "working first",
    "requires_action first",
    "working first",
    "requires_action first",
    "completed first",
  ]);
});

test("a reload keeps the session, a quit closes it, and a switch closes the others of the process", () => {
  const { host, tracker, alive } = scene();
  tracker.observe(event("input", { prompt: "One" }));
  tracker.observe(event("session_shutdown", { reason: "reload" }));
  tracker.observe({ ...event("input", { prompt: "Two" }), sessionIdentifier: "second" });
  tracker.observe({ ...event("session_switch"), sessionIdentifier: "second" });
  tracker.observe({ ...event("agent_start"), sessionIdentifier: "third", processIdentifier: 42 });
  tracker.observe({
    ...event("session_shutdown", { reason: "quit" }),
    sessionIdentifier: "second",
  });
  alive.delete(42);
  tracker.closeSessionsWhoseProcessIsGone();

  expect(
    host.calls.filter((call) => call.startsWith("closed") || call.startsWith("started")),
  ).toEqual([
    "started first",
    "started second",
    "closed first",
    "started third",
    "closed second",
    "closed third",
  ]);
});

test("a plan is approved, or sent back with the note, from the notch", async () => {
  const { host, tracker } = scene();
  tracker.observe(event("input", { prompt: "Plan the release" }));
  const review = event("plan_review_requested", { review: "r1", plan: "# Release\n1. Tag" });

  host.answer = () => Promise.resolve({ outcome: "selected", optionId: "approve" });
  expect(await tracker.review(review, new AbortController().signal)).toEqual({ choice: "execute" });
  host.answer = () =>
    Promise.resolve({ outcome: "selected", optionId: "keep", note: "Add a rollback" });
  expect(await tracker.review(review, new AbortController().signal)).toEqual({
    choice: "refine",
    feedback: "Add a rollback",
  });
  host.answer = () => Promise.resolve({ outcome: "selected", optionId: "keep" });
  expect(await tracker.review(review, new AbortController().signal)).toEqual({
    choice: "refine",
    feedback: "Keep planning: the plan was not approved in Blossom.",
  });
  host.answer = () => Promise.resolve({ outcome: "cancelled" });
  expect(await tracker.review(review, new AbortController().signal)).toBeUndefined();

  expect(host.requests[0]?.toolCall).toMatchObject({
    title: "Leave plan mode and start on this plan",
    kind: "switch_mode",
    content: [{ type: "content", content: { type: "text", text: "# Release\n1. Tag" } }],
  });
  expect(host.requests[0]?.options.map((option) => option.optionId)).toEqual(["approve", "keep"]);
  expect(
    host.calls.filter((call) => call.startsWith("requires") || call.startsWith("working")),
  ).toEqual([
    "requires_action first",
    "working first",
    "requires_action first",
    "working first",
    "requires_action first",
    "working first",
    "requires_action first",
    "working first",
  ]);
});

test("a plan answered in the agent withdraws the request, and an unknown session asks nothing", async () => {
  const { host, tracker } = scene();
  tracker.observe(event("input", { prompt: "Plan" }));
  let withdrawn = false;
  host.answer = (_, withdrawal) =>
    new Promise((resolve) => {
      withdrawal.addEventListener("abort", () => {
        withdrawn = true;
        resolve({ outcome: "cancelled" });
      });
    });

  const answered = tracker.review(
    event("plan_review_requested", { review: "r1", plan: "# Plan" }),
    new AbortController().signal,
  );
  tracker.observe(event("plan_review_resolved", { review: "r1" }));

  expect(await answered).toBeUndefined();
  expect(withdrawn).toBe(true);
  expect(
    await tracker.review(
      {
        ...event("plan_review_requested", { review: "r2", plan: "# Plan" }),
        sessionIdentifier: "x",
      },
      new AbortController().signal,
    ),
  ).toBeUndefined();
  expect(host.requests).toHaveLength(1);
});
