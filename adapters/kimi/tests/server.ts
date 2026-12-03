import { afterEach, expect, test } from "bun:test";
import { lstatSync, mkdtempSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import type { HookEvent } from "../source/hook/event.ts";
import { listenForKimiHooks } from "../source/hook/server.ts";
import { SessionTracker } from "../source/session/tracker.ts";
import { hookBody } from "./body.ts";
import { RecordingHost } from "./host.ts";

class Scene {
  readonly root = mkdtempSync("/tmp/blossom");
  readonly socketPath = join(this.root, "kimi", "socket");
  readonly observed: HookEvent[] = [];
  #stopListening: (() => void) | undefined;

  async listen(observe: (event: HookEvent) => void = (event) => this.observed.push(event)) {
    this.#stopListening = await listenForKimiHooks({ observe }, this.socketPath);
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
  const names = ["UserPromptSubmit", "PreToolUse", "PermissionRequest", "Stop"];

  for (const name of names) {
    const response = await scene.post(JSON.stringify(hookBody("first", name)));
    expect(response.status).toBe(200);
    expect(await response.text()).toBe("");
  }
  await until(() => scene.observed.length === names.length);

  expect(scene.observed.map((event) => event.name)).toEqual(names);
});

test("the process of the header reaches the event only when it is a positive integer", async () => {
  const scene = openScene();
  await scene.listen();
  const headers = ["4821", "0", "-4821", "48.21", "4821 4822", "evil", "99999999999999999999"];

  for (const header of headers) {
    await scene.post(JSON.stringify(hookBody("first", "Stop")), { "Blossom-Process": header });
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
    JSON.stringify({ sessionId: "first", hook_event_name: "Stop" }),
    JSON.stringify({ event: "Stop", payload: { sessionId: "first" } }),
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

test("a session goes from its prompt to closed through the socket, with no request", async () => {
  const scene = openScene();
  const host = new RecordingHost();
  const tracker = new SessionTracker(host, "kimi", () => true);
  await scene.listen((event) => tracker.observe(event));
  const call = { tool_name: "Bash", tool_call_id: "call-1" };
  const bodies = [
    hookBody("first", "UserPromptSubmit", { prompt: [{ type: "text", text: "hi" }] }),
    hookBody("first", "PreToolUse", { ...call, tool_input: { command: "ls" } }),
    hookBody("first", "PermissionRequest", { ...call, agent_id: "main" }),
    hookBody("first", "PermissionResult", { ...call, agent_id: "main", decision: "approved" }),
    hookBody("first", "PostToolUse", { ...call, tool_output: "notch.swift" }),
    hookBody("first", "Stop", { turn_id: 1, finish_reason: "stop", response_text: "Done" }),
    hookBody("first", "SessionEnd", { reason: "exit" }),
  ];

  for (const body of bodies) {
    await scene.post(JSON.stringify(body));
  }
  await until(() => host.calls.includes("closed first"));

  expect(host.calls).toEqual([
    "started first kimi",
    "requires_action first",
    "working first",
    "completed first",
    "closed first",
  ]);
});
