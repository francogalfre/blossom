import { expect, test } from "bun:test";
import type { HookDecision } from "../source/hook/decision.ts";
import { SessionTracker } from "../source/session/tracker.ts";
import { eventOf, hook } from "./body.ts";
import { RecordingHost } from "./host.ts";

const allowance: HookDecision = { hookSpecificOutput: { decision: { behavior: "allow" } } };
const denial: HookDecision = {
  hookSpecificOutput: { decision: { behavior: "deny", message: "Rejected in Blossom." } },
};

class Scene {
  readonly host = new RecordingHost();
  readonly #tracker = new SessionTracker(this.host, "kiro", () => true);

  ask(
    sessionIdentifier: string,
    fields: object,
    abandoned = new AbortController().signal,
  ): Promise<HookDecision | undefined> {
    return this.#tracker.decide(
      eventOf(hook(sessionIdentifier, "PermissionRequest", fields)),
      abandoned,
    );
  }

  observe(sessionIdentifier: string, eventName: string, fields: object = {}): void {
    this.#tracker.observe(eventOf(hook(sessionIdentifier, eventName, fields)));
  }
}

function bash(command: string): object {
  return {
    tool_name: "execute_bash",
    tool_input: { command },
    permission: { capability: "shell", command },
  };
}

function read(path: string): object {
  return {
    tool_name: "read_file",
    tool_input: { path },
    permission: { capability: "fs_read", paths: [path] },
  };
}

async function isAnswered(decision: Promise<HookDecision | undefined>): Promise<boolean> {
  const unanswered = Symbol("unanswered");
  await Bun.sleep(0);
  return (await Promise.race([decision, Promise.resolve(unanswered)])) !== unanswered;
}

function withdrawnAfter(eventName: string, fields: object = {}): boolean[] {
  const scene = new Scene();
  void scene.ask("first", bash("touch own.txt"));
  void scene.ask("first", read("/home/user/notes/todo.md"));
  void scene.ask("second", bash("touch own.txt"));
  scene.observe("first", eventName, fields);
  return scene.host.withdrawn();
}

test("a permission request is raised with the tool call as its title, to allow or reject", () => {
  const scene = new Scene();
  void scene.ask("first", bash("touch probe.txt"));
  void scene.ask("first", read("/home/user/notes/todo.md"));
  void scene.ask("first", { tool_name: "mcp_tracker_close", tool_input: { issue: 7 } });

  expect(scene.host.raised.map((raised) => raised.request.toolCall.title)).toEqual([
    "touch probe.txt",
    "read_file /home/user/notes/todo.md",
    'mcp_tracker_close {"issue":7}',
  ]);
  expect(scene.host.raised.map((raised) => raised.request.options)).toEqual(
    scene.host.raised.map(() => [
      { optionId: "allow", name: "Allow", kind: "allow_once" },
      { optionId: "reject", name: "Reject", kind: "reject_once" },
    ]),
  );
  expect(new Set(scene.host.raised.map((raised) => raised.request.toolCall.toolCallId)).size).toBe(
    3,
  );
});

test("a permission request starts a session the adapter does not know, working", () => {
  const scene = new Scene();
  void scene.ask("first", bash("touch probe.txt"));
  scene.observe("second", "UserPromptSubmit", { prompt: "hi" });
  scene.observe("second", "Stop");
  void scene.ask("second", bash("touch probe.txt"));

  expect(scene.host.calls).toEqual([
    "started first kiro",
    "started second kiro",
    "completed second",
    "working second",
  ]);
  expect(scene.host.raised.map((raised) => raised.sessionWasStarted)).toEqual([true, true]);
});

test("allow and reject become the decision kiro documents", async () => {
  const scene = new Scene();
  const allowed = scene.ask("first", bash("touch allowed.txt"));
  const rejected = scene.ask("first", bash("touch rejected.txt"));
  scene.host.answer(0, { outcome: "selected", optionId: "allow" });
  scene.host.answer(1, { outcome: "selected", optionId: "reject" });

  expect(await allowed).toEqual(allowance);
  expect(await rejected).toEqual(denial);
  expect(scene.host.calls).toEqual(["started first kiro"]);
});

test("a request cancelled, answered with an option not offered or of another shape leaves the prompt to the terminal", async () => {
  const outcomes: unknown[] = [
    { outcome: "cancelled" },
    { outcome: "selected", optionId: "always" },
    { outcome: "selected" },
    "allow",
  ];

  for (const outcome of outcomes) {
    const scene = new Scene();
    const decision = scene.ask("first", bash("touch probe.txt"));
    scene.host.raised[0]?.answer(outcome as never);

    expect(await decision).toBeUndefined();
    expect(scene.host.calls).toEqual(["started first kiro", "requires_action first"]);
  }
});

test("a hook that kiro abandons withdraws its request, and the session needs you in the terminal", async () => {
  const scene = new Scene();
  const abandonment = new AbortController();
  const decision = scene.ask("first", bash("touch probe.txt"), abandonment.signal);
  abandonment.abort();

  expect(await decision).toBeUndefined();
  expect(scene.host.withdrawn()).toEqual([true]);
  expect(scene.host.calls).toEqual(["started first kiro", "requires_action first"]);

  scene.observe("first", "PostToolUse", bash("touch probe.txt"));
  expect(scene.host.calls.at(-1)).toBe("working first");
});

test("a permission request without a tool raises nothing", async () => {
  const scene = new Scene();

  expect(await scene.ask("first", { tool_input: { command: "ls" } })).toBeUndefined();
  expect(scene.host.raised).toEqual([]);
});

test("a tool that ran withdraws the request for that tool call only, and the session keeps working", async () => {
  const scene = new Scene();
  const first = scene.ask("first", bash("touch first.txt"));
  void scene.ask("first", bash("touch second.txt"));
  void scene.ask("first", read("/home/user/notes/todo.md"));
  scene.observe("first", "PostToolUse", bash("touch first.txt"));

  expect(await first).toBeUndefined();
  expect(scene.host.withdrawn()).toEqual([true, false, false]);
  expect(scene.host.calls).toEqual(["started first kiro"]);
});

test("of two identical requests, the run of the one allowed in blossom leaves the other pending", async () => {
  const scene = new Scene();
  const allowed = scene.ask("first", bash("touch same.txt"));
  const other = scene.ask("first", bash("touch same.txt"));
  scene.host.answer(0, { outcome: "selected", optionId: "allow" });
  await allowed;
  scene.observe("first", "PostToolUse", bash("touch same.txt"));

  expect(await isAnswered(other)).toBe(false);
  scene.observe("first", "PostToolUse", bash("touch same.txt"));
  expect(await isAnswered(other)).toBe(true);
});

test("a rejected request expects no run", async () => {
  const scene = new Scene();
  const rejected = scene.ask("first", bash("touch same.txt"));
  const other = scene.ask("first", bash("touch same.txt"));
  scene.host.answer(0, { outcome: "selected", optionId: "reject" });
  await rejected;
  scene.observe("first", "PostToolUse", bash("touch same.txt"));

  expect(await isAnswered(other)).toBe(true);
});

test("a tool that ran in one session withdraws no request of another", () => {
  const scene = new Scene();
  void scene.ask("first", bash("touch same.txt"));
  scene.observe("second", "UserPromptSubmit");
  scene.observe("second", "PostToolUse", bash("touch same.txt"));

  expect(scene.host.withdrawn()).toEqual([false]);
});

test("the end of a turn, a new prompt and the end of the session withdraw every request of the session", () => {
  for (const eventName of ["Stop", "UserPromptSubmit", "SessionEnd"]) {
    expect(withdrawnAfter(eventName)).toEqual([true, true, false]);
  }
});

test("other events withdraw nothing", () => {
  for (const eventName of ["PreToolUse", "SubagentStop", "PreCompact", "SessionStart"]) {
    expect(withdrawnAfter(eventName, { tool_name: "execute_bash" })).toEqual([false, false, false]);
  }
});

test("a request withdrawn because kiro moved on gets no decision and leaves the status to kiro", async () => {
  const scene = new Scene();
  const decision = scene.ask("first", bash("touch probe.txt"));
  scene.observe("first", "Stop");
  scene.host.answer(0, { outcome: "selected", optionId: "allow" });

  expect(await decision).toBeUndefined();
  expect(scene.host.calls).toEqual(["started first kiro", "completed first"]);
});

test("an answer settles its own request and leaves the others pending", async () => {
  const scene = new Scene();
  const first = scene.ask("first", bash("touch first.txt"));
  const second = scene.ask("first", bash("touch second.txt"));
  scene.host.answer(1, { outcome: "selected", optionId: "reject" });

  expect(await second).toEqual(denial);
  expect(await isAnswered(first)).toBe(false);
  expect(scene.host.withdrawn()).toEqual([false, false]);
});
