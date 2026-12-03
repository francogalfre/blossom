import { afterAll, expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { ExtensionSessionTracker, listenForExtensionEvents } from "@blossom/adapter";
import { gajaeCodeTools } from "../source/tools.ts";
import { RecordingHost } from "./host.ts";

type Handler = (event: Record<string, unknown>, context: never) => unknown;

class GajaeCodeDouble {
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

const home = mkdtempSync("/tmp/blossom");
const socketPath = join(home, "Library", "Application Support", "Blossom", "gjc", "socket");
process.env.HOME = home;
for (const variable of Object.keys(process.env)) {
  if (
    /^(TERM_PROGRAM|__CFBundleIdentifier|ITERM_|TMUX|WEZTERM_|KITTY_|ZELLIJ|CMUX_|ZED_)/u.test(
      variable,
    )
  ) {
    delete process.env[variable];
  }
}
process.env.TERM_PROGRAM = "ghostty";
const { default: blossom } = await import("../extension.ts");
const source = readFileSync(join(import.meta.dir, "..", "extension.ts"), "utf8");

afterAll(() => rmSync(home, { recursive: true, force: true }));

function contextOf(sessionIdentifier: string, kind = "main", folder = join(home, "notch")): object {
  return {
    cwd: folder,
    sessionManager: { getSessionId: () => sessionIdentifier },
    sessionMetadata: { kind, taskDepth: kind === "main" ? 0 : 1 },
  };
}

function loaded(): GajaeCodeDouble {
  const gajaeCode = new GajaeCodeDouble();
  blossom(gajaeCode);
  return gajaeCode;
}

async function eventually(condition: () => boolean): Promise<void> {
  for (let attempt = 0; attempt < 500 && !condition(); attempt++) {
    await Bun.sleep(10);
  }
  expect(condition()).toBe(true);
}

async function listening(): Promise<{ host: RecordingHost; stop: () => Promise<void> }> {
  const host = new RecordingHost();
  const tracker = new ExtensionSessionTracker(host, "gjc", gajaeCodeTools, () => true);
  const stopListening = await listenForExtensionEvents("gjc", tracker, socketPath, 0);
  const stop = async (): Promise<void> => {
    stopListening();
    for (let attempt = 0; attempt < 100 && existsSync(socketPath); attempt++) {
      await Bun.sleep(10);
    }
  };
  return { host, stop };
}

function bodiesReceived(): { bodies: Record<string, unknown>[]; stop: () => void } {
  mkdirSync(dirname(socketPath), { recursive: true, mode: 0o700 });
  rmSync(socketPath, { force: true });
  const bodies: Record<string, unknown>[] = [];
  const server = Bun.serve({
    unix: socketPath,
    async fetch(request) {
      bodies.push((await request.json()) as Record<string, unknown>);
      return new Response();
    },
  });
  return { bodies, stop: () => void server.stop(true) };
}

test("the module listens to the events it reports and to nothing that could change gajae-code", () => {
  expect([...loaded().handlers.keys()].toSorted()).toEqual([
    "agent_end",
    "agent_failed",
    "agent_start",
    "input",
    "session_shutdown",
    "session_switch",
    "tool_execution_end",
    "tool_execution_start",
  ]);
  expect(source).not.toContain('"tool_call"');
  expect(source).not.toContain('"tool_result"');
});

test("the module is one file that imports node:http alone and reads, writes and logs nothing", () => {
  expect(source.split("\n").filter((line) => line.startsWith("import "))).toEqual([
    'import { request } from "node:http";',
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

test("a turn of gajae-code reaches the notch in order, and its ask needs you", async () => {
  const { host, stop } = await listening();
  const gajaeCode = loaded();
  const first = contextOf("first");

  gajaeCode.emit(
    "input",
    { text: "Tidy the changelog\nand the readme", source: "interactive" },
    first,
  );
  gajaeCode.emit("agent_start", {}, first);
  gajaeCode.emit(
    "tool_execution_start",
    { toolCallId: "1", toolName: "ask", args: { questions: [] } },
    first,
  );
  gajaeCode.emit(
    "tool_execution_end",
    { toolCallId: "1", toolName: "ask", result: {}, isError: false },
    first,
  );
  gajaeCode.emit(
    "tool_execution_start",
    { toolCallId: "2", toolName: "read", args: { path: "/a/b/changelog.md" } },
    first,
  );
  gajaeCode.emit(
    "tool_execution_start",
    { toolCallId: "3", toolName: "read", args: { path: "/a/b/notes.md" } },
    contextOf("first", "sub"),
  );
  gajaeCode.emit(
    "tool_execution_end",
    { toolCallId: "2", toolName: "read", result: {}, isError: false },
    first,
  );
  gajaeCode.emit(
    "agent_end",
    { messages: [], stopReason: "maintenance", maintenanceOutcome: "compacted" },
    first,
  );
  gajaeCode.emit("agent_start", {}, first);
  gajaeCode.emit("agent_end", { messages: [], stopReason: "completed" }, first);
  gajaeCode.emit("input", { text: "Again", source: "interactive" }, first);
  gajaeCode.emit("agent_failed", { error: { code: "provider", message: "down" } }, first);
  gajaeCode.emit("session_switch", { reason: "new" }, contextOf("second"));
  gajaeCode.emit("input", { text: "Next", source: "interactive" }, contextOf("second"));
  gajaeCode.emit("session_switch", { reason: "new" }, contextOf("second"));
  gajaeCode.emit("session_shutdown", {}, contextOf("second"));

  await eventually(() => host.calls.includes("closed second"));
  await stop();
  expect(host.calls).toEqual([
    "started first gjc",
    "first titled Tidy the changelog of notch",
    "requires_action first",
    "first plans Asking a question:in_progress",
    "working first",
    "first plans Asking a question:completed",
    'first does ""',
    "first plans Asking a question:completed, Read changelog.md:in_progress",
    'first does "Read changelog.md"',
    "first plans Asking a question:completed, Read changelog.md:completed",
    'first does ""',
    "completed first",
    "working first",
    "first plans",
    "completed first",
    "closed first",
    "started second gjc",
    "second titled Next of notch",
    "closed second",
  ]);
});

test("the module sends a few fields of each event and never what a tool printed or ran", async () => {
  const { bodies, stop } = bodiesReceived();
  const gajaeCode = loaded();
  const context = contextOf("first", "main", "/Users/someone/blossom");

  gajaeCode.emit(
    "input",
    { text: "b".repeat(5000), source: "interactive", images: [{ data: "png" }] },
    context,
  );
  gajaeCode.emit(
    "tool_execution_start",
    { toolCallId: "1", toolName: "bash", args: { command: "cat secret" }, intent: "secret" },
    context,
  );
  gajaeCode.emit(
    "tool_execution_end",
    {
      toolCallId: "1",
      toolName: "bash",
      result: { content: [{ type: "text", text: "secret" }] },
      isError: true,
    },
    context,
  );
  gajaeCode.emit(
    "agent_end",
    { messages: [{ role: "assistant", content: "secret" }], stopReason: "completed" },
    context,
  );
  gajaeCode.emit("agent_failed", { error: { code: "x", message: "secret" } }, context);

  await eventually(() => bodies.length === 5);
  stop();
  expect(bodies).toEqual([
    {
      event: "input",
      session: "first",
      folder: "/Users/someone/blossom",
      prompt: "b".repeat(4096),
      terminal: { variables: { TERM_PROGRAM: "ghostty" }, processes: [process.pid, process.ppid] },
    },
    {
      event: "tool_execution_start",
      session: "first",
      folder: "/Users/someone/blossom",
      call: "1",
      tool: "bash",
    },
    {
      event: "tool_execution_end",
      session: "first",
      folder: "/Users/someone/blossom",
      call: "1",
      tool: "bash",
      failed: true,
    },
    { event: "agent_end", session: "first", folder: "/Users/someone/blossom", continues: false },
    { event: "agent_end", session: "first", folder: "/Users/someone/blossom" },
  ]);
  expect(JSON.stringify(bodies)).not.toContain("secret");
});

test("without blossom, gajae-code notices nothing: no handler throws, waits or returns a promise", async () => {
  rmSync(socketPath, { force: true });
  const gajaeCode = loaded();
  const broken = {
    get cwd(): string {
      throw new Error("the runtime was replaced");
    },
    sessionManager: { getSessionId: () => "first" },
  };
  const started = performance.now();

  for (const name of gajaeCode.handlers.keys()) {
    expect(
      gajaeCode.emit(name, { text: "hi", toolCallId: "1", toolName: "read" }, contextOf("first")),
    ).toBeUndefined();
    expect(gajaeCode.emit(name, {}, broken)).toBeUndefined();
    expect(gajaeCode.emit(name, {}, {})).toBeUndefined();
  }

  expect(performance.now() - started).toBeLessThan(200);
  await Bun.sleep(200);
});

test("an adapter that never answers costs gajae-code nothing and the posts wait one second each at most", async () => {
  mkdirSync(dirname(socketPath), { recursive: true, mode: 0o700 });
  rmSync(socketPath, { force: true });
  const arrived: number[] = [];
  const server = Bun.serve({
    unix: socketPath,
    fetch() {
      arrived.push(performance.now());
      return new Promise<Response>(() => undefined);
    },
  });
  const gajaeCode = loaded();
  const started = performance.now();

  gajaeCode.emit("agent_start", {}, contextOf("first"));
  gajaeCode.emit("agent_end", { stopReason: "completed" }, contextOf("first"));

  expect(performance.now() - started).toBeLessThan(50);
  await eventually(() => arrived.length === 2);
  void server.stop(true);
  expect((arrived[1] ?? 0) - (arrived[0] ?? 0)).toBeGreaterThan(900);
});

test("an adapter that restarts gets the posts that follow", async () => {
  const gajaeCode = loaded();
  for (const round of ["first", "second"]) {
    while (existsSync(socketPath)) {
      rmSync(socketPath, { force: true });
    }
    const { bodies, stop } = bodiesReceived();
    gajaeCode.emit("agent_start", {}, contextOf(round));
    await eventually(() => bodies.length === 1);
    stop();
    expect(bodies[0]?.session).toBe(round);
  }
});
