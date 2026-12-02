import { afterEach, expect, test } from "bun:test";
import { lstatSync, mkdtempSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import type { HookEvent } from "../source/hook/event.ts";
import { listenForAntigravityHooks } from "../source/hook/server.ts";
import { SessionTracker } from "../source/session/tracker.ts";
import { hookBody } from "./body.ts";
import { RecordingHost } from "./host.ts";

class Scene {
  readonly root = mkdtempSync("/tmp/blossom");
  readonly socketPath = join(this.root, "antigravity", "socket");
  readonly observed: HookEvent[] = [];
  #stopListening: (() => void) | undefined;

  async listen(observe: (event: HookEvent) => void = (event) => this.observed.push(event)) {
    this.#stopListening = await listenForAntigravityHooks({ observe }, this.socketPath);
  }

  post(body: string, headers: Record<string, string> = {}): Promise<Response> {
    return fetch("http://localhost/", { unix: this.socketPath, method: "POST", body, headers });
  }

  close(): void {
    this.#stopListening?.();
    rmSync(this.root, { recursive: true });
  }
}

const scenes: Scene[] = [];

function openScene(): Scene {
  const scene = new Scene();
  scenes.push(scene);
  return scene;
}

async function until(holds: () => boolean): Promise<void> {
  while (!holds()) {
    await Bun.sleep(1);
  }
}

afterEach(() => {
  for (const scene of scenes.splice(0)) {
    scene.close();
  }
});

test("the folder is the user's alone and so is the socket", async () => {
  const scene = openScene();
  await scene.listen();

  expect(lstatSync(dirname(scene.socketPath)).mode & 0o777).toBe(0o700);
  expect(lstatSync(scene.socketPath).isSocket()).toBe(true);
  expect(lstatSync(scene.socketPath).mode & 0o777).toBe(0o600);
});

test("every event is answered at once with nothing, and observed in the order it came", async () => {
  const scene = openScene();
  await scene.listen();
  const names = ["PreInvocation", "PreToolUse", "PostToolUse", "Stop"];

  for (const name of names) {
    const response = await scene.post(JSON.stringify(hookBody("first", name)));
    expect(response.status).toBe(200);
    expect(await response.text()).toBe("");
  }
  await until(() => scene.observed.length === names.length);

  expect(scene.observed.map((event) => event.name)).toEqual(names);
});

test("a question is answered with nothing too, so the question stays in the terminal", async () => {
  const scene = openScene();
  await scene.listen();

  const response = await scene.post(
    JSON.stringify(hookBody("first", "PreToolUse", { toolCall: { name: "ask_question" } })),
  );

  expect(response.status).toBe(200);
  expect(await response.text()).toBe("");
});

test("the process of the header reaches the event only when it is a positive integer", async () => {
  const scene = openScene();
  await scene.listen();
  const headers = ["4821", "0", "-4821", "48.21", "4821 4822", "evil", "99999999999999999999"];

  for (const header of headers) {
    await scene.post(JSON.stringify(hookBody("first", "Stop")), {
      "Blossom-Process": header,
    });
  }
  await until(() => scene.observed.length === headers.length);

  expect(scene.observed.map((event) => event.processIdentifier)).toEqual([
    4821,
    undefined,
    undefined,
    undefined,
    undefined,
    undefined,
    undefined,
  ]);
});

test("a body that is not a hook event is answered with nothing and observed by nobody", async () => {
  const scene = openScene();
  await scene.listen();
  const bodies = [
    "",
    "not json",
    '{"event":"Stop","payload":',
    "[]",
    "null",
    JSON.stringify({ conversationId: "first" }),
  ];

  for (const body of bodies) {
    const response = await scene.post(body);
    expect(response.status).toBe(200);
    expect(await response.text()).toBe("");
  }
  await scene.post(JSON.stringify(hookBody("second", "Stop")));
  await until(() => scene.observed.length > 0);

  expect(scene.observed.map((event) => event.sessionIdentifier)).toEqual(["second"]);
});

test("an observer that fails still leaves the hook an empty answer", async () => {
  const scene = openScene();
  await scene.listen(() => {
    throw new Error("the observer failed");
  });

  const response = await scene.post(JSON.stringify(hookBody("first", "Stop")));

  expect(response.status).toBe(200);
  expect(await response.text()).toBe("");
});

test("a session goes from its invocation to done through the socket, with no request", async () => {
  const scene = openScene();
  const host = new RecordingHost();
  const tracker = new SessionTracker(host, "antigravity", () => true);
  await scene.listen((event) => tracker.observe(event));
  const call = { id: "toolu_01", name: "run_command", args: { CommandLine: "ls" } };
  const bodies = [
    hookBody("first", "PreInvocation", { cwd: "/Users/someone/blossom", lastUserInput: "hi" }),
    hookBody("first", "PreToolUse", { toolCall: call, stepIdx: 1 }),
    hookBody("first", "PostToolUse", { toolCall: call, stepIdx: 1, error: "" }),
    hookBody("first", "PreToolUse", { toolCall: { id: "toolu_02", name: "ask_question" } }),
    hookBody("first", "PostToolUse", { toolCall: { id: "toolu_02", name: "ask_question" } }),
    hookBody("first", "Stop", { terminationReason: "NO_TOOL_CALL", fullyIdle: true }),
  ];

  for (const body of bodies) {
    await scene.post(JSON.stringify(body));
  }
  await until(() => host.calls.includes("completed first"));

  expect(host.calls).toEqual([
    "started first antigravity",
    "requires_action first",
    "working first",
    "completed first",
  ]);
});
