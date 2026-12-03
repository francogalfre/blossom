import { afterAll, expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { ExtensionSessionTracker, listenForExtensionEvents } from "@blossom/adapter";
import { mimoCodeTools } from "../source/tools.ts";
import { RecordingHost } from "./host.ts";

type Hooks = Record<string, (...input: unknown[]) => unknown>;

const home = mkdtempSync("/tmp/blossom");
const folder = join(home, "notch");
const socketPath = join(home, "Library", "Application Support", "Blossom", "mimo", "socket");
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
process.env.TERM_PROGRAM = "WezTerm";
const { default: blossom } = await import("../plugin.ts");
const source = readFileSync(join(import.meta.dir, "..", "plugin.ts"), "utf8");

afterAll(() => rmSync(home, { recursive: true, force: true }));

class MiMoCodeDouble {
  readonly hooks: Hooks;

  constructor(directory = folder) {
    this.hooks = blossom({ directory }) as unknown as Hooks;
  }

  publish(type: string, properties: Record<string, unknown>): unknown {
    return this.hooks.event?.({ event: { type, properties } });
  }

  prompt(sessionID: string, ...texts: (string | { text: string; synthetic: boolean })[]): unknown {
    return this.hooks["chat.message"]?.(
      { sessionID, agent: "build" },
      {
        message: { id: "m", sessionID, role: "user" },
        parts: texts.map((text) =>
          typeof text === "string" ? { type: "text", text } : { type: "text", ...text },
        ),
      },
    );
  }

  status(sessionID: string, type: string): void {
    this.publish("session.status", { sessionID, status: { type } });
  }

  tool(sessionID: string, callID: string, tool: string, state: Record<string, unknown>): void {
    this.publish("message.part.updated", {
      sessionID,
      part: { id: `p${callID}`, sessionID, messageID: "m", type: "tool", callID, tool, state },
      time: 1,
    });
  }
}

async function eventually(condition: () => boolean): Promise<void> {
  for (let attempt = 0; attempt < 500 && !condition(); attempt++) {
    await Bun.sleep(10);
  }
  expect(condition()).toBe(true);
}

async function listening(): Promise<{ host: RecordingHost; stop: () => Promise<void> }> {
  const host = new RecordingHost();
  const tracker = new ExtensionSessionTracker(host, "mimo", mimoCodeTools, () => true);
  const stopListening = await listenForExtensionEvents("mimo", tracker, socketPath, 0);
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

test("the plugin hooks the events and the prompt alone, never a tool or a permission", () => {
  expect(Object.keys(new MiMoCodeDouble().hooks).toSorted()).toEqual(["chat.message", "event"]);
  for (const hook of [
    '"tool.execute.before"',
    '"tool.execute.after"',
    '"permission.ask"',
    '"chat.params"',
    "session.pre",
  ]) {
    expect(source).not.toContain(hook);
  }
});

test("the plugin is one file that imports node:http alone and reads, writes and logs nothing", () => {
  expect(source.split("\n").filter((line) => line.startsWith("import "))).toEqual([
    'import { request } from "node:http";',
  ]);
  for (const forbidden of [
    "require(",
    "import(",
    "fetch(",
    "client",
    "console.",
    "readFile",
    "writeFile",
    "spawn",
    "exec(",
    "$`",
    "process.stdout",
    "process.stderr",
    "eval(",
  ]) {
    expect(source).not.toContain(forbidden);
  }
});

test("a turn of mimocode reaches the notch, and its permissions and questions need you", async () => {
  const { host, stop } = await listening();
  const mimo = new MiMoCodeDouble();

  mimo.publish("session.created", { sessionID: "ses_a", info: { id: "ses_a", directory: folder } });
  mimo.prompt("ses_a", { text: "<context/>", synthetic: true }, "Rename the notch module\nplease");
  mimo.status("ses_a", "busy");
  mimo.tool("ses_a", "c1", "read", { status: "pending", input: {}, raw: "" });
  mimo.tool("ses_a", "c1", "read", {
    status: "running",
    input: { file_path: "/a/b/notch.ts" },
    time: { start: 1 },
  });
  mimo.tool("ses_a", "c1", "read", {
    status: "running",
    input: { file_path: "/a/b/notch.ts" },
    title: "notch.ts",
    time: { start: 1 },
  });
  mimo.tool("ses_a", "c1", "read", { status: "completed", input: {}, output: "secret" });
  mimo.publish("permission.asked", {
    id: "per_1",
    sessionID: "ses_a",
    permission: "bash",
    patterns: ["git push"],
    metadata: {},
    always: [],
  });
  mimo.publish("permission.replied", { sessionID: "ses_a", requestID: "per_1", reply: "once" });
  mimo.publish("session.created", {
    sessionID: "ses_child",
    info: { id: "ses_child", parentID: "ses_a", directory: folder },
  });
  mimo.prompt("ses_child", "Look for the callers");
  mimo.status("ses_child", "busy");
  mimo.tool("ses_child", "c2", "grep", { status: "running", input: {}, time: { start: 2 } });
  mimo.publish("question.asked", { id: "que_1", sessionID: "ses_child", questions: [] });
  mimo.publish("question.rejected", { sessionID: "ses_child", requestID: "que_1" });
  mimo.status("ses_child", "idle");
  mimo.tool("ses_a", "c3", "bash", { status: "running", input: { command: "ls" }, time: {} });
  mimo.tool("ses_a", "c3", "bash", { status: "error", input: {}, error: "secret" });
  mimo.status("ses_a", "retry");
  mimo.status("ses_a", "idle");
  mimo.publish("session.deleted", { sessionID: "ses_a", info: { id: "ses_a" } });

  await eventually(() => host.calls.includes("closed ses_a"));
  await stop();
  expect(host.calls).toEqual([
    "started ses_a mimo",
    "ses_a titled Rename the notch module of notch",
    "ses_a plans Read notch.ts:in_progress",
    'ses_a does "Read notch.ts"',
    "ses_a plans Read notch.ts:completed",
    'ses_a does ""',
    "requires_action ses_a",
    "working ses_a",
    "requires_action ses_a",
    "working ses_a",
    "ses_a plans Read notch.ts:completed, Running a command:in_progress",
    'ses_a does "Running a command"',
    "ses_a plans Read notch.ts:completed, Running a command:failed",
    'ses_a does ""',
    "completed ses_a",
    "closed ses_a",
  ]);
});

test("the plugin sends a few fields of each event and never what a tool ran or printed", async () => {
  const { bodies, stop } = bodiesReceived();
  const mimo = new MiMoCodeDouble("/Users/someone/blossom");

  mimo.prompt("ses_b", "d".repeat(5000));
  mimo.tool("ses_b", "c1", "bash", {
    status: "running",
    input: { command: "cat secret", description: "secret" },
    title: "secret",
    metadata: { output: "secret" },
    time: { start: 1 },
  });
  mimo.tool("ses_b", "c1", "bash", {
    status: "completed",
    input: { command: "cat secret" },
    output: "secret",
    title: "secret",
    metadata: {},
    time: { start: 1, end: 2 },
  });
  mimo.publish("permission.asked", {
    id: "per_2",
    sessionID: "ses_b",
    permission: "edit",
    patterns: ["secret"],
    metadata: { diff: "secret" },
    always: ["secret"],
  });
  mimo.publish("message.part.updated", {
    sessionID: "ses_b",
    part: { type: "text", sessionID: "ses_b", text: "secret" },
  });
  mimo.publish("session.updated", { sessionID: "ses_b", info: { title: "secret" } });

  await eventually(() => bodies.length === 4);
  await Bun.sleep(100);
  stop();
  expect(bodies).toEqual([
    {
      event: "input",
      session: "ses_b",
      folder: "/Users/someone/blossom",
      prompt: "d".repeat(4096),
      terminal: { variables: { TERM_PROGRAM: "WezTerm" }, processes: [process.pid, process.ppid] },
    },
    {
      event: "tool_execution_start",
      session: "ses_b",
      folder: "/Users/someone/blossom",
      call: "c1",
      tool: "bash",
    },
    {
      event: "tool_execution_end",
      session: "ses_b",
      folder: "/Users/someone/blossom",
      call: "c1",
      tool: "bash",
      failed: false,
    },
    {
      event: "tool_approval_requested",
      session: "ses_b",
      folder: "/Users/someone/blossom",
      call: "per_2",
      tool: "edit",
    },
  ]);
  expect(JSON.stringify(bodies)).not.toContain("secret");
});

test("without blossom, mimocode notices nothing: no hook throws, waits or returns a promise", async () => {
  rmSync(socketPath, { force: true });
  const mimo = new MiMoCodeDouble();
  const hostile = {
    get type(): string {
      throw new Error("the bus went away");
    },
  };
  const started = performance.now();

  for (const type of ["session.status", "message.part.updated", "permission.asked", "nothing"]) {
    expect(mimo.publish(type, {})).toBeUndefined();
    expect(mimo.publish(type, { sessionID: "ses_c", status: { type: "busy" } })).toBeUndefined();
  }
  expect(mimo.hooks.event?.({ event: hostile })).toBeUndefined();
  expect(mimo.hooks.event?.({})).toBeUndefined();
  expect(mimo.prompt("ses_c", "hi")).toBeUndefined();
  expect(mimo.hooks["chat.message"]?.({}, {})).toBeUndefined();
  expect(mimo.hooks["chat.message"]?.(undefined, undefined)).toBeUndefined();

  expect(performance.now() - started).toBeLessThan(200);
  await Bun.sleep(200);
});

test("an adapter that never answers costs mimocode nothing and the posts wait one second each at most", async () => {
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
  const mimo = new MiMoCodeDouble();
  const started = performance.now();

  mimo.status("ses_d", "busy");
  mimo.status("ses_d", "idle");

  expect(performance.now() - started).toBeLessThan(50);
  await eventually(() => arrived.length === 2);
  void server.stop(true);
  expect((arrived[1] ?? 0) - (arrived[0] ?? 0)).toBeGreaterThan(900);
});

test("an adapter that restarts gets the posts that follow", async () => {
  const mimo = new MiMoCodeDouble();
  for (const round of ["ses_e", "ses_f"]) {
    while (existsSync(socketPath)) {
      rmSync(socketPath, { force: true });
    }
    const { bodies, stop } = bodiesReceived();
    mimo.status(round, "busy");
    await eventually(() => bodies.length === 1);
    stop();
    expect(bodies[0]?.session).toBe(round);
  }
});
