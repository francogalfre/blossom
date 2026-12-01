import { afterEach, expect, spyOn, test } from "bun:test";
import type { Host } from "@blossom/adapter";
import { lstatSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { listenForCodexHooks } from "../source/hook/server.ts";
import { SessionTracker } from "../source/session/tracker.ts";
import { Clock } from "./clock.ts";
import { RecordingHost } from "./host.ts";
import { hook } from "./payload.ts";

const permission = hook("first", "PermissionRequest", {
  tool_name: "Bash",
  tool_input: { command: "touch probe.txt" },
});

class Scene {
  readonly host = new RecordingHost();
  readonly root = mkdtempSync("/tmp/blossom");
  readonly socketPath = join(this.root, "codex", "socket");
  #stopListening: (() => void) | undefined;

  async listen(millisecondsAHookIsHeld = 75_000, host: Host = this.host): Promise<void> {
    this.#stopListening = await listenForCodexHooks(
      new SessionTracker(host, "codex", () => true, 65_000, new Clock().runAfter),
      this.socketPath,
      millisecondsAHookIsHeld,
    );
  }

  post(payload: object, signal?: AbortSignal): Promise<Response> {
    return fetch("http://localhost/", {
      unix: this.socketPath,
      method: "POST",
      body: JSON.stringify(payload),
      headers: { "Blossom-Process": "4821" },
      ...(signal === undefined ? {} : { signal }),
    });
  }

  close(): void {
    this.#stopListening?.();
    rmSync(this.root, { recursive: true });
  }
}

const scenes: Scene[] = [];

async function openScene(millisecondsAHookIsHeld?: number): Promise<Scene> {
  const scene = new Scene();
  scenes.push(scene);
  await scene.listen(millisecondsAHookIsHeld);
  return scene;
}

async function until(condition: () => boolean): Promise<void> {
  while (!condition()) {
    await Bun.sleep(1);
  }
}

afterEach(() => {
  for (const scene of scenes.splice(0)) {
    scene.close();
  }
});

test("the socket of codex is the user's alone", async () => {
  const scene = await openScene();

  expect(lstatSync(join(scene.root, "codex")).mode & 0o777).toBe(0o700);
  expect(lstatSync(scene.socketPath).mode & 0o777).toBe(0o600);
});

test("an observation is answered at once with nothing, and then reported", async () => {
  const scene = await openScene();
  const response = await scene.post(hook("first", "UserPromptSubmit"));

  expect(response.status).toBe(200);
  expect(await response.text()).toBe("");
  await until(() => scene.host.calls.length === 1);
  expect(scene.host.calls).toEqual(["started first codex"]);
});

test("a permission is held until blossom answers, and the answer is the response", async () => {
  const scene = await openScene();
  const response = scene.post(permission);
  await until(() => scene.host.raised.length === 1);
  scene.host.answer(0, { outcome: "selected", optionId: "allow" });

  expect(await (await response).json()).toEqual({
    hookSpecificOutput: { hookEventName: "PermissionRequest", decision: { behavior: "allow" } },
  });
});

test("a hook that gives up withdraws its request, and the session waits for the user", async () => {
  const scene = await openScene();
  const client = new AbortController();
  const response = scene.post(permission, client.signal);
  await until(() => scene.host.raised.length === 1);
  client.abort();

  await expect(response).rejects.toThrow();
  await until(() => scene.host.withdrawn()[0] === true);
  await until(() => scene.host.calls.length === 2);
  expect(scene.host.calls).toEqual(["started first codex", "requires_action first"]);
});

test("a request whose answer fails gets nothing, never an allow", async () => {
  const scene = new Scene();
  scenes.push(scene);
  const reported = spyOn(console, "error").mockImplementation(() => {});
  await scene.listen(75_000, {
    startSession: () => {},
    updateSession: () => {},
    nameSession: () => {},
    reportActivity: () => {},
    updateStages: () => {},
    reportSubagents: () => {},
    reportContext: () => {},
    reportPlan: () => {},
    reportOutput: () => {},
    closeSession: () => {},
    requestPermission: () => Promise.reject(new Error("the host is gone")),
    askQuestion: () => Promise.reject(new Error("the host is gone")),
  });
  const response = await scene.post(permission);

  expect(response.status).toBe(200);
  expect(await response.text()).toBe("");
  expect(reported.mock.calls.map(([line]) => String(line))).toEqual([
    "codex adapter: a hook could not be handled. Error: the host is gone",
  ]);
  reported.mockRestore();
});

test("a request nobody answers gets nothing once the adapter stops holding it", async () => {
  const scene = await openScene(50);
  const response = await scene.post(permission);

  expect(response.status).toBe(200);
  expect(await response.text()).toBe("");
  expect(scene.host.withdrawn()).toEqual([true]);
  expect(scene.host.calls).toEqual(["started first codex", "requires_action first"]);
});
