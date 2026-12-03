import { afterAll, expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { ExtensionSessionTracker, listenForExtensionEvents } from "@blossom/adapter";
import { RecordingHost } from "./host.ts";

type Handler = (event: Record<string, unknown>, context: object) => unknown;

class AmpDouble {
  readonly handlers = new Map<string, Handler>();
  readonly system: { workspaceRoot: { toString(): string } | null };

  constructor(workspaceRoot: string | null) {
    this.system = {
      workspaceRoot: workspaceRoot === null ? null : { toString: () => workspaceRoot },
    };
  }

  on(name: string, handler: Handler): void {
    if (this.handlers.has(name)) {
      throw new Error(`the plugin listens to ${name} twice`);
    }
    this.handlers.set(name, handler);
  }

  emit(name: string, event: Record<string, unknown>): unknown {
    const handler = this.handlers.get(name);
    if (handler === undefined) {
      throw new Error(`the plugin does not listen to ${name}`);
    }
    return handler(event, { thread: event.thread });
  }
}

const home = mkdtempSync("/tmp/blossom");
const socketPath = join(home, "Library", "Application Support", "Blossom", "amp", "socket");
const noToolIsSeen = { commonNames: new Map(), files: new Map(), asking: new Set<string>() };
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
process.env.TERM_PROGRAM = "iTerm.app";
const { default: blossom } = await import("../plugin.ts");
const source = readFileSync(join(import.meta.dir, "..", "plugin.ts"), "utf8");

afterAll(() => rmSync(home, { recursive: true, force: true }));

function loaded(workspaceRoot: string | null = `file://${home}/notch%20app`): AmpDouble {
  const amp = new AmpDouble(workspaceRoot);
  blossom(amp);
  return amp;
}

function thread(identifier: string): { id: string } {
  return { id: identifier };
}

async function eventually(condition: () => boolean): Promise<void> {
  for (let attempt = 0; attempt < 500 && !condition(); attempt++) {
    await Bun.sleep(10);
  }
  expect(condition()).toBe(true);
}

async function listening(): Promise<{ host: RecordingHost; stop: () => Promise<void> }> {
  const host = new RecordingHost();
  const tracker = new ExtensionSessionTracker(host, "amp", noToolIsSeen, () => true);
  const stopListening = await listenForExtensionEvents("amp", tracker, socketPath, 0);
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

test("the plugin listens to the start and the end of a turn alone, never to a tool call", () => {
  expect([...loaded().handlers.keys()].toSorted()).toEqual(["agent.end", "agent.start"]);
  expect(source).not.toContain('"tool.call"');
  expect(source).not.toContain('"tool.result"');
  expect(source).not.toContain('"changes.prompt"');
});

test("the plugin is one file that imports node:http alone and reads, writes and logs nothing", () => {
  expect(source.split("\n").filter((line) => line.startsWith("import "))).toEqual([
    'import { request } from "node:http";',
  ]);
  for (const forbidden of [
    "require(",
    "import(",
    "fetch(",
    "console.",
    "logger",
    "readFile",
    "writeFile",
    "spawn",
    "exec(",
    ".$",
    "process.stdout",
    "process.stderr",
    "eval(",
  ]) {
    expect(source).not.toContain(forbidden);
  }
});

test("a turn of amp reaches the notch, titled by its prompt and named after its folder", async () => {
  const { host, stop } = await listening();
  const amp = loaded();

  amp.emit("agent.start", {
    thread: thread("T-first"),
    message: "Fix the release script\nand its test",
    id: 1,
  });
  amp.emit("agent.end", { thread: thread("T-first"), message: "", id: 1, status: "done" });
  amp.emit("agent.start", { thread: thread("T-second"), message: "Explain the notch", id: "m" });
  amp.emit("agent.end", {
    thread: thread("T-second"),
    message: "",
    id: "m",
    status: "error",
    messages: [],
  });

  await eventually(() => host.calls.includes("completed T-second"));
  await stop();
  expect(host.calls).toEqual([
    "started T-first amp",
    "T-first titled Fix the release script of notch app",
    "completed T-first",
    "started T-second amp",
    "T-second titled Explain the notch of notch app",
    "completed T-second",
  ]);
});

test("the plugin sends the prompt cut, the thread and the folder, never what the model answered", async () => {
  const { bodies, stop } = bodiesReceived();
  const amp = loaded();

  amp.emit("agent.start", { thread: thread("T-first"), message: "c".repeat(5000), id: 1 });
  amp.emit("agent.end", {
    thread: thread("T-first"),
    message: "c".repeat(5000),
    id: 1,
    status: "done",
    messages: [{ role: "assistant", content: "secret" }],
  });
  const withoutWorkspace = loaded(null);
  withoutWorkspace.emit("agent.end", { thread: thread("T-other"), status: "cancelled" });
  const remote = loaded("vscode-remote://machine/home/someone");
  remote.emit("agent.end", { thread: thread("T-remote"), status: "done" });

  await eventually(() => bodies.length === 4);
  stop();
  expect(bodies).toEqual([
    {
      event: "input",
      session: "T-first",
      folder: `${home}/notch app`,
      prompt: "c".repeat(4096),
      terminal: {
        variables: { TERM_PROGRAM: "iTerm.app" },
        processes: [process.pid, process.ppid],
      },
    },
    { event: "agent_end", session: "T-first", folder: `${home}/notch app` },
    { event: "agent_end", session: "T-other" },
    { event: "agent_end", session: "T-remote" },
  ]);
  expect(JSON.stringify(bodies)).not.toContain("secret");
});

test("without blossom, amp notices nothing: a turn starts unchanged and nothing waits or throws", async () => {
  rmSync(socketPath, { force: true });
  const amp = loaded();
  const broken = new AmpDouble(null);
  Object.defineProperty(broken, "system", {
    get() {
      throw new Error("the plugin host went away");
    },
  });
  blossom(broken);
  const started = performance.now();

  for (const plugin of [amp, broken]) {
    expect(plugin.emit("agent.start", { thread: thread("T-first"), message: "hi" })).toEqual({});
    expect(plugin.emit("agent.start", {})).toEqual({});
    expect(plugin.emit("agent.end", { thread: thread("T-first") })).toBeUndefined();
    expect(plugin.emit("agent.end", {})).toBeUndefined();
  }

  expect(performance.now() - started).toBeLessThan(200);
  await Bun.sleep(200);
});

test("an adapter that never answers costs amp nothing and the posts wait one second each at most", async () => {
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
  const amp = loaded();
  const started = performance.now();

  amp.emit("agent.start", { thread: thread("T-first"), message: "hi" });
  amp.emit("agent.end", { thread: thread("T-first"), status: "done" });

  expect(performance.now() - started).toBeLessThan(50);
  await eventually(() => arrived.length === 2);
  void server.stop(true);
  expect((arrived[1] ?? 0) - (arrived[0] ?? 0)).toBeGreaterThan(900);
});

test("an adapter that restarts gets the posts that follow", async () => {
  const amp = loaded();
  for (const round of ["T-first", "T-second"]) {
    while (existsSync(socketPath)) {
      rmSync(socketPath, { force: true });
    }
    const { bodies, stop } = bodiesReceived();
    amp.emit("agent.end", { thread: thread(round), status: "done" });
    await eventually(() => bodies.length === 1);
    stop();
    expect(bodies[0]?.session).toBe(round);
  }
});
