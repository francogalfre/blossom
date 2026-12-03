import { afterAll, expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { ExtensionSessionTracker, listenForExtensionEvents } from "@blossom/adapter";
import { piTools } from "../source/tools.ts";
import { RecordingHost } from "./host.ts";

type Handler = (event: Record<string, unknown>, context: never) => unknown;

class PiDouble {
  readonly handlers = new Map<string, Handler>();

  on(name: string, handler: Handler): void {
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
const socketPath = join(home, "Library", "Application Support", "Blossom", "pi", "socket");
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
process.env.TERM_PROGRAM = "Apple_Terminal";
process.env.TMUX_PANE = "%3\r\nBlossom-Process: 1";
const { default: blossom } = await import("../extension.ts");
const source = readFileSync(join(import.meta.dir, "..", "extension.ts"), "utf8");

afterAll(() => rmSync(home, { recursive: true, force: true }));

function contextOf(sessionIdentifier: string, folder = join(home, "notch")): object {
  return { cwd: folder, sessionManager: { getSessionId: () => sessionIdentifier } };
}

function loaded(): PiDouble {
  const pi = new PiDouble();
  blossom(pi);
  return pi;
}

async function eventually(condition: () => boolean): Promise<void> {
  for (let attempt = 0; attempt < 500 && !condition(); attempt++) {
    await Bun.sleep(10);
  }
  expect(condition()).toBe(true);
}

async function listening(): Promise<{ host: RecordingHost; stop: () => Promise<void> }> {
  const host = new RecordingHost();
  const tracker = new ExtensionSessionTracker(host, "pi", piTools, () => true);
  const stopListening = await listenForExtensionEvents("pi", tracker, socketPath, 0);
  const stop = async (): Promise<void> => {
    stopListening();
    for (let attempt = 0; attempt < 100 && existsSync(socketPath); attempt++) {
      await Bun.sleep(10);
    }
  };
  return { host, stop };
}

function bodiesReceived(): {
  bodies: Record<string, unknown>[];
  headers: Headers[];
  stop: () => void;
} {
  mkdirSync(dirname(socketPath), { recursive: true, mode: 0o700 });
  rmSync(socketPath, { force: true });
  const bodies: Record<string, unknown>[] = [];
  const headers: Headers[] = [];
  const server = Bun.serve({
    unix: socketPath,
    async fetch(request) {
      headers.push(request.headers);
      bodies.push((await request.json()) as Record<string, unknown>);
      return new Response();
    },
  });
  return { bodies, headers, stop: () => void server.stop(true) };
}

test("the module listens to the events it reports and to nothing that could change pi", () => {
  expect([...loaded().handlers.keys()].toSorted()).toEqual([
    "agent_settled",
    "agent_start",
    "input",
    "session_shutdown",
    "tool_execution_end",
    "tool_execution_start",
    "ui_prompt_end",
    "ui_prompt_start",
  ]);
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

test("a turn of pi reaches the notch through its module, in order", async () => {
  const { host, stop } = await listening();
  const pi = loaded();
  const context = contextOf("first");

  pi.emit(
    "input",
    { text: "Fix the flaky notch tests\nwith the log", source: "interactive" },
    context,
  );
  pi.emit("agent_start", {}, context);
  pi.emit(
    "tool_execution_start",
    { toolCallId: "1", toolName: "read", args: { path: "/a/b/main.ts" } },
    context,
  );
  pi.emit(
    "tool_execution_start",
    { toolCallId: "2", toolName: "bash", args: { command: "rm -rf build" } },
    context,
  );
  pi.emit(
    "tool_execution_end",
    { toolCallId: "1", toolName: "read", result: { content: [] }, isError: false },
    context,
  );
  pi.emit(
    "tool_execution_end",
    { toolCallId: "2", toolName: "bash", result: {}, isError: true },
    context,
  );
  pi.emit("ui_prompt_start", { reason: "ui_prompt", kind: "confirm", title: "Allow?" }, context);
  pi.emit("ui_prompt_end", { reason: "ui_prompt", kind: "confirm" }, context);
  pi.emit("agent_settled", { aborted: false }, context);
  pi.emit("session_shutdown", { reason: "reload" }, context);
  pi.emit("session_shutdown", { reason: "quit" }, context);

  await eventually(() => host.calls.includes("closed first"));
  await stop();
  expect(host.calls).toEqual([
    "started first pi",
    "first titled Fix the flaky notch tests of notch",
    "first plans Read main.ts:in_progress",
    'first does "Read main.ts"',
    "first plans Read main.ts:in_progress, Running a command:in_progress",
    'first does "Running a command"',
    "first plans Read main.ts:completed, Running a command:in_progress",
    "first plans Read main.ts:completed, Running a command:failed",
    'first does ""',
    "requires_action first",
    "working first",
    "completed first",
    "closed first",
  ]);
  expect(host.places).toHaveLength(1);
  expect(host.places[0]).toMatchObject({
    program: "Apple_Terminal",
    processes: [process.pid, process.ppid],
  });
  expect(host.places[0]?.tmuxPane).toBeUndefined();
});

test("the module sends a few fields of each event and never what a tool printed or ran", async () => {
  const { bodies, headers, stop } = bodiesReceived();
  const pi = loaded();
  const context = contextOf("first", "/Users/someone/blossom");

  pi.emit(
    "input",
    { text: `${"a".repeat(5000)}`, source: "interactive", images: [{ data: "png" }] },
    context,
  );
  pi.emit(
    "tool_execution_start",
    { toolCallId: "1", toolName: "bash", args: { command: "cat secret", timeout: 5 } },
    context,
  );
  pi.emit(
    "tool_execution_end",
    {
      toolCallId: "1",
      toolName: "bash",
      result: { content: [{ type: "text", text: "secret" }] },
      isError: false,
    },
    context,
  );

  await eventually(() => bodies.length === 3);
  stop();
  expect(bodies[0]).toEqual({
    event: "input",
    session: "first",
    folder: "/Users/someone/blossom",
    prompt: "a".repeat(4096),
    terminal: {
      variables: { TERM_PROGRAM: "Apple_Terminal", TMUX_PANE: "%3\r\nBlossom-Process: 1" },
      processes: [process.pid, process.ppid],
    },
  });
  expect(bodies[1]).toEqual({
    event: "tool_execution_start",
    session: "first",
    folder: "/Users/someone/blossom",
    call: "1",
    tool: "bash",
  });
  expect(bodies[2]).toEqual({
    event: "tool_execution_end",
    session: "first",
    folder: "/Users/someone/blossom",
    call: "1",
    tool: "bash",
    failed: false,
  });
  expect(JSON.stringify(bodies)).not.toContain("secret");
  expect(headers.map((header) => header.get("Blossom-Process"))).toEqual([
    String(process.pid),
    String(process.pid),
    String(process.pid),
  ]);
});

test("without blossom, pi notices nothing: no handler throws, waits or returns a promise", async () => {
  rmSync(socketPath, { force: true });
  const pi = loaded();
  const broken = {
    get cwd(): string {
      throw new Error("the runtime was replaced");
    },
    sessionManager: { getSessionId: () => "first" },
  };
  const started = performance.now();

  for (const name of pi.handlers.keys()) {
    expect(
      pi.emit(name, { text: "hi", toolCallId: "1", toolName: "read" }, contextOf("first")),
    ).toBeUndefined();
    expect(pi.emit(name, {}, broken)).toBeUndefined();
    expect(pi.emit(name, {}, {})).toBeUndefined();
  }

  expect(performance.now() - started).toBeLessThan(200);
  await Bun.sleep(200);
});

test("an adapter that never answers costs pi nothing and the posts wait one second each at most", async () => {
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
  const pi = loaded();
  const started = performance.now();

  pi.emit("agent_start", {}, contextOf("first"));
  pi.emit("agent_settled", {}, contextOf("first"));

  expect(performance.now() - started).toBeLessThan(50);
  await eventually(() => arrived.length === 2);
  void server.stop(true);
  expect((arrived[1] ?? 0) - (arrived[0] ?? 0)).toBeGreaterThan(900);
});

test("an adapter that restarts gets the posts that follow", async () => {
  const pi = loaded();
  for (const round of ["first", "second"]) {
    while (existsSync(socketPath)) {
      rmSync(socketPath, { force: true });
    }
    const { bodies, stop } = bodiesReceived();
    pi.emit("agent_start", {}, contextOf(round));
    await eventually(() => bodies.length === 1);
    stop();
    expect(bodies[0]?.session).toBe(round);
  }
});
