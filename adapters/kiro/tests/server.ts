import { afterEach, expect, test } from "bun:test";
import { lstatSync, mkdtempSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import type { HookDecision } from "../source/hook/decision.ts";
import type { HookEvent } from "../source/hook/event.ts";
import { listenForKiroHooks } from "../source/hook/server.ts";
import { SessionTracker } from "../source/session/tracker.ts";
import { hook } from "./body.ts";
import { RecordingHost } from "./host.ts";

interface Listener {
  observe(event: HookEvent): void;
  decide(event: HookEvent, abandoned: AbortSignal): Promise<HookDecision | undefined>;
}

class Scene {
  readonly root = mkdtempSync("/tmp/blossom");
  readonly socketPath = join(this.root, "kiro", "socket");
  readonly observed: HookEvent[] = [];
  #stopListening: (() => void) | undefined;

  async listen(
    listener: Listener = {
      observe: (event) => this.observed.push(event),
      decide: () => Promise.resolve(undefined),
    },
    millisecondsAHookIsHeld = 5_000,
  ) {
    this.#stopListening = await listenForKiroHooks(
      listener,
      this.socketPath,
      millisecondsAHookIsHeld,
    );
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

test("every event but a permission is answered at once with nothing, and observed in order", async () => {
  const scene = openScene();
  await scene.listen();
  const names = ["UserPromptSubmit", "PreToolUse", "PostToolUse", "Stop", "SessionEnd"];

  for (const name of names) {
    const response = await scene.post(JSON.stringify(hook("first", name)));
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
    await scene.post(JSON.stringify(hook("first", "Stop")), { "Blossom-Process": header });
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
  const bodies = ["", "not json", '{"session_id":', "[]", "null", JSON.stringify({ cwd: "/" })];

  for (const body of bodies) {
    const response = await scene.post(body);
    expect(response.status).toBe(200);
    expect(await response.text()).toBe("");
  }
  await scene.post(JSON.stringify(hook("second", "Stop")));
  await until(() => scene.observed.length > 0);

  expect(scene.observed.map((event) => event.sessionIdentifier)).toEqual(["second"]);
});

test("a permission is held until blossom answers, and the answer is the body of the response", async () => {
  const scene = openScene();
  const host = new RecordingHost();
  await scene.listen(new SessionTracker(host, "kiro", () => true));

  const response = scene.post(
    JSON.stringify(
      hook("first", "PermissionRequest", {
        tool_name: "execute_bash",
        tool_input: { command: "ls" },
      }),
    ),
  );
  await until(() => host.raised.length === 1);
  host.answer(0, { outcome: "selected", optionId: "allow" });

  expect(await (await response).json()).toEqual({
    hookSpecificOutput: { decision: { behavior: "allow" } },
  });
});

test("a permission held past its time is answered with nothing and left to the terminal", async () => {
  const scene = openScene();
  const host = new RecordingHost();
  await scene.listen(new SessionTracker(host, "kiro", () => true), 50);

  const response = await scene.post(
    JSON.stringify(hook("first", "PermissionRequest", { tool_name: "read_file" })),
  );

  expect(await response.text()).toBe("");
  expect(host.withdrawn()).toEqual([true]);
  expect(host.calls).toEqual(["started first kiro", "requires_action first"]);
});

test("a session goes from its prompt to closed through the socket", async () => {
  const scene = openScene();
  const host = new RecordingHost();
  await scene.listen(new SessionTracker(host, "kiro", () => true));
  const payloads = [
    hook("first", "UserPromptSubmit", { prompt: "hi" }),
    hook("first", "PreToolUse", { tool_name: "execute_bash", tool_input: { command: "ls" } }),
    hook("first", "PostToolUse", { tool_name: "execute_bash", tool_response: { success: true } }),
    hook("first", "Stop"),
    hook("first", "SessionEnd"),
  ];

  for (const payload of payloads) {
    await scene.post(JSON.stringify(payload));
  }
  await until(() => host.calls.includes("closed first"));

  expect(host.calls).toEqual(["started first kiro", "completed first", "closed first"]);
});
