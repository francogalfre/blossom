import { afterEach, expect, test } from "bun:test";
import { lstatSync, mkdtempSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import type { HookEvent } from "../source/hook/event.ts";
import { listenForGeminiCliHooks } from "../source/hook/server.ts";
import { SessionTracker } from "../source/session/tracker.ts";
import { RecordingHost } from "./host.ts";
import { confirmation, uncapturedPayload } from "./uncaptured.ts";

class Scene {
  readonly root = mkdtempSync("/tmp/blossom");
  readonly socketPath = join(this.root, "gemini", "socket");
  readonly observed: HookEvent[] = [];
  #stopListening: (() => void) | undefined;

  async listen(observe: (event: HookEvent) => void = (event) => this.observed.push(event)) {
    this.#stopListening = await listenForGeminiCliHooks({ observe }, this.socketPath);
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
  const names = ["BeforeAgent", "BeforeTool", "Notification", "AfterTool", "AfterAgent"];

  for (const name of names) {
    const response = await scene.post(JSON.stringify(uncapturedPayload("first", name)));
    expect(response.status).toBe(200);
    expect(await response.text()).toBe("");
  }
  await until(() => scene.observed.length === names.length);

  expect(scene.observed.map((event) => event.name)).toEqual(names);
});

test("an event named like a permission of another agent is not held", async () => {
  const scene = openScene();
  await scene.listen();

  const response = await scene.post(
    JSON.stringify(uncapturedPayload("first", "PermissionRequest", { tool_name: "Bash" })),
  );

  expect(await response.text()).toBe("");
  await until(() => scene.observed.length === 1);
});

test("the process of the header reaches the event only when it is a positive integer", async () => {
  const scene = openScene();
  await scene.listen();
  const headers = ["4821", "0", "-4821", "48.21", "4821 4822", "evil", "99999999999999999999"];

  for (const header of headers) {
    await scene.post(JSON.stringify(uncapturedPayload("first", "BeforeAgent")), {
      "Blossom-Process": header,
    });
  }
  await scene.post(JSON.stringify(uncapturedPayload("first", "BeforeAgent")));
  await until(() => scene.observed.length === headers.length + 1);

  expect(scene.observed.map((event) => event.processIdentifier)).toEqual([
    4821,
    undefined,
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

  for (const body of ["not json", "[]", JSON.stringify({ session_id: "first" })]) {
    const response = await scene.post(body);
    expect(response.status).toBe(200);
    expect(await response.text()).toBe("");
  }
  await scene.post(JSON.stringify(uncapturedPayload("second", "BeforeAgent")));
  await until(() => scene.observed.length > 0);

  expect(scene.observed.map((event) => event.sessionIdentifier)).toEqual(["second"]);
});

test("an observer that fails still leaves the hook an empty answer", async () => {
  const scene = openScene();
  await scene.listen(() => {
    throw new Error("the observer failed");
  });

  const response = await scene.post(JSON.stringify(uncapturedPayload("first", "BeforeAgent")));

  expect(response.status).toBe(200);
  expect(await response.text()).toBe("");
});

test("a session goes from its first prompt to closed through the socket, with no request", async () => {
  const scene = openScene();
  const host = new RecordingHost();
  const tracker = new SessionTracker(host, "gemini", () => true);
  await scene.listen((event) => tracker.observe(event));
  const events: [string, object][] = [
    ["BeforeAgent", { prompt: "touch probe.txt" }],
    ["BeforeTool", { tool_name: "run_shell_command" }],
    ["Notification", confirmation],
    ["AfterTool", { tool_name: "run_shell_command" }],
    ["AfterAgent", { prompt_response: "Done." }],
    ["SessionEnd", { reason: "exit" }],
  ];

  for (const [name, fields] of events) {
    await scene.post(JSON.stringify(uncapturedPayload("first", name, fields)));
  }
  await until(() => host.calls.includes("closed first"));

  expect(host.calls).toEqual([
    "started first gemini",
    "requires_action first",
    "working first",
    "completed first",
    "closed first",
  ]);
});
