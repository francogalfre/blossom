import { afterAll, expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { ExtensionSessionTracker, listenForExtensionEvents } from "@blossom/adapter";
import { ohMyPiTools } from "../source/tools.ts";
import { RecordingHost } from "./host.ts";

type Handler = (event: Record<string, unknown>, context: never) => unknown;

class OhMyPiDouble {
  readonly handlers = new Map<string, Handler>();

  on(name: string, handler: Handler): void {
    if (this.handlers.has(name)) {
      throw new Error(`the module listens to ${name} twice`);
    }
    this.handlers.set(name, handler);
  }

  emit(name: string, event: Record<string, unknown>, context: object): unknown {
    const handler = this.handlers.get(name);
    if (handler === undefined) {
      throw new Error(`the module does not listen to ${name}`);
    }
    return handler({ type: name, ...event }, context as never);
  }
}

class ContextDouble {
  readonly resolved: unknown[][] = [];
  readonly sessionManager: { getSessionId: () => string };
  readonly cwd: string;
  readonly agent: { kind: string };

  constructor(sessionIdentifier: string, kind = "main") {
    this.sessionManager = { getSessionId: () => sessionIdentifier };
    this.cwd = join(home, "notch");
    this.agent = { kind };
  }

  resolvePlanReview(...answer: unknown[]): boolean {
    this.resolved.push(answer);
    return true;
  }
}

const home = mkdtempSync("/tmp/blossom");
const socketPath = join(home, "Library", "Application Support", "Blossom", "omp", "socket");
process.env.HOME = home;
const { default: blossom } = await import("../extension.ts");
const source = readFileSync(join(import.meta.dir, "..", "extension.ts"), "utf8");

afterAll(() => rmSync(home, { recursive: true, force: true }));

function loaded(): OhMyPiDouble {
  const ohMyPi = new OhMyPiDouble();
  blossom(ohMyPi);
  return ohMyPi;
}

async function eventually(condition: () => boolean): Promise<void> {
  for (let attempt = 0; attempt < 500 && !condition(); attempt++) {
    await Bun.sleep(10);
  }
  expect(condition()).toBe(true);
}

async function listening(): Promise<{ host: RecordingHost; stop: () => Promise<void> }> {
  const host = new RecordingHost();
  const tracker = new ExtensionSessionTracker(host, "omp", ohMyPiTools, () => true);
  const stopListening = await listenForExtensionEvents("omp", tracker, socketPath, 60_000);
  const stop = async (): Promise<void> => {
    stopListening();
    for (let attempt = 0; attempt < 100 && existsSync(socketPath); attempt++) {
      await Bun.sleep(10);
    }
  };
  return { host, stop };
}

test("the module listens to the events it reports and answers nothing but a plan review", () => {
  expect([...loaded().handlers.keys()].toSorted()).toEqual([
    "agent_end",
    "agent_start",
    "input",
    "plan_review_requested",
    "plan_review_resolved",
    "session_shutdown",
    "session_switch",
    "tool_approval_requested",
    "tool_approval_resolved",
    "tool_execution_end",
    "tool_execution_start",
  ]);
  expect(source).not.toContain('"tool_call"');
  expect(source).not.toContain('"tool_result"');
});

test("the module is one file that imports node:http alone and reads, writes and logs nothing", () => {
  expect(source.split("\n").filter((line) => line.startsWith("import "))).toEqual([
    'import { type ClientRequest, request } from "node:http";',
  ]);
  for (const forbidden of [
    "require(",
    "import(",
    "fetch(",
    "console.",
    "readFile",
    "writeFile",
    "spawn",
    "exec(",
    "process.stdout",
    "process.stderr",
    "eval(",
  ]) {
    expect(source).not.toContain(forbidden);
  }
});

test("a turn of oh my pi reaches the notch, and waits for an answer or an approval need you", async () => {
  const { host, stop } = await listening();
  const ohMyPi = loaded();
  const first = new ContextDouble("first");

  ohMyPi.emit("input", { text: "Ship the release notes", source: "interactive" }, first);
  ohMyPi.emit("agent_start", {}, first);
  ohMyPi.emit(
    "tool_execution_start",
    { toolCallId: "1", toolName: "ask", args: { question: "Which?" } },
    first,
  );
  ohMyPi.emit(
    "tool_execution_end",
    { toolCallId: "1", toolName: "ask", result: {}, isError: false },
    first,
  );
  ohMyPi.emit(
    "tool_approval_requested",
    { sessionId: "first", toolCallId: "2", toolName: "bash", approvalMode: "always-ask" },
    first,
  );
  ohMyPi.emit(
    "tool_execution_start",
    { toolCallId: "2", toolName: "bash", args: { command: "git push" } },
    first,
  );
  ohMyPi.emit(
    "tool_approval_resolved",
    { sessionId: "first", toolCallId: "2", toolName: "bash", approved: true },
    first,
  );
  ohMyPi.emit(
    "tool_execution_end",
    { toolCallId: "2", toolName: "bash", result: {}, isError: false },
    first,
  );
  ohMyPi.emit("agent_end", { messages: [], willContinue: true }, first);
  ohMyPi.emit("agent_end", { messages: [] }, first);
  ohMyPi.emit(
    "tool_execution_start",
    { toolCallId: "3", toolName: "read", args: { path: "/a/notes.md" } },
    new ContextDouble("first", "sub"),
  );
  ohMyPi.emit("session_switch", { reason: "new" }, new ContextDouble("second"));
  ohMyPi.emit("input", { text: "Next", source: "interactive" }, new ContextDouble("second"));
  ohMyPi.emit("session_switch", { reason: "new" }, new ContextDouble("second"));
  ohMyPi.emit("session_shutdown", {}, new ContextDouble("second"));

  await eventually(() => host.calls.includes("closed second"));
  await stop();
  expect(host.calls).toEqual([
    "started first omp",
    "first titled Ship the release notes of notch",
    "requires_action first",
    "first plans Asking a question:in_progress",
    "working first",
    "first plans Asking a question:completed",
    'first does ""',
    "requires_action first",
    "first plans Asking a question:completed, Running a command:in_progress",
    "working first",
    'first does "Running a command"',
    "first plans Asking a question:completed, Running a command:completed",
    'first does ""',
    "completed first",
    "closed first",
    "started second omp",
    "second titled Next of notch",
    "closed second",
  ]);
});

test("a plan review is approved, or sent back with the note, from the notch", async () => {
  const { host, stop } = await listening();
  const ohMyPi = loaded();
  const context = new ContextDouble("first");
  ohMyPi.emit("input", { text: "Plan the release", source: "interactive" }, context);

  host.answer = () => Promise.resolve({ outcome: "selected", optionId: "approve" });
  ohMyPi.emit(
    "plan_review_requested",
    {
      reviewId: "r1",
      sessionId: "first",
      title: "Plan",
      planFilePath: "local://plan.md",
      planContent: "# Release\n1. Tag",
      options: [],
    },
    context,
  );
  await eventually(() => context.resolved.length === 1);
  host.answer = () =>
    Promise.resolve({ outcome: "selected", optionId: "keep", note: "Add a rollback" });
  ohMyPi.emit(
    "plan_review_requested",
    {
      reviewId: "r2",
      sessionId: "first",
      title: "Plan",
      planFilePath: "local://plan.md",
      planContent: "# Release",
      options: [],
    },
    context,
  );
  await eventually(() => context.resolved.length === 2);
  await stop();

  expect(context.resolved).toEqual([
    ["r1", "execute"],
    ["r2", "refine", { feedback: "Add a rollback" }],
  ]);
  expect(host.requests[0]?.toolCall.content).toEqual([
    { type: "content", content: { type: "text", text: "# Release\n1. Tag" } },
  ]);
});

test("a plan review answered in oh my pi withdraws the request and answers nothing", async () => {
  const { host, stop } = await listening();
  const ohMyPi = loaded();
  const context = new ContextDouble("first");
  let withdrawn = false;
  host.answer = (withdrawal) =>
    new Promise((resolve) => {
      withdrawal?.addEventListener("abort", () => {
        withdrawn = true;
        resolve({ outcome: "selected", optionId: "approve" });
      });
    });
  ohMyPi.emit("input", { text: "Plan", source: "interactive" }, context);
  ohMyPi.emit(
    "plan_review_requested",
    {
      reviewId: "r1",
      sessionId: "first",
      title: "Plan",
      planFilePath: "local://plan.md",
      planContent: "# Plan",
      options: [],
    },
    context,
  );
  await eventually(() => host.requests.length === 1);

  ohMyPi.emit(
    "plan_review_resolved",
    { reviewId: "r1", sessionId: "first", choice: "execute", by: "local" },
    context,
  );

  await eventually(() => withdrawn && host.calls.at(-1) === "working first");
  await Bun.sleep(100);
  await stop();
  expect(context.resolved).toEqual([]);
});

test("a plan review left when blossom quits answers nothing, and the posts that follow arrive", async () => {
  const first = await listening();
  const ohMyPi = loaded();
  const context = new ContextDouble("first");
  first.host.answer = () => new Promise(() => undefined);
  ohMyPi.emit("input", { text: "Plan", source: "interactive" }, context);
  ohMyPi.emit(
    "plan_review_requested",
    {
      reviewId: "r1",
      sessionId: "first",
      title: "Plan",
      planFilePath: "local://plan.md",
      planContent: "# Plan",
      options: [],
    },
    context,
  );
  await eventually(() => first.host.requests.length === 1);

  await first.stop();
  const second = await listening();
  ohMyPi.emit("input", { text: "Again", source: "interactive" }, context);

  await eventually(() => second.host.calls.includes("started first omp"));
  await second.stop();
  expect(context.resolved).toEqual([]);
});

test("without blossom, oh my pi notices nothing: no handler throws, waits or returns a promise", async () => {
  rmSync(socketPath, { force: true });
  mkdirSync(dirname(socketPath), { recursive: true });
  const ohMyPi = loaded();
  const broken = {
    get cwd(): string {
      throw new Error("the runtime was replaced");
    },
    sessionManager: { getSessionId: () => "first" },
  };
  const started = performance.now();

  for (const name of ohMyPi.handlers.keys()) {
    expect(
      ohMyPi.emit(name, { reviewId: "r1", planContent: "# Plan" }, new ContextDouble("first")),
    ).toBeUndefined();
    expect(ohMyPi.emit(name, {}, broken)).toBeUndefined();
    expect(ohMyPi.emit(name, {}, {})).toBeUndefined();
  }

  expect(performance.now() - started).toBeLessThan(200);
  await Bun.sleep(200);
});
