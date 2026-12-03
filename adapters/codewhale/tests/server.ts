import { afterEach, expect, test } from "bun:test";
import { lstatSync, mkdtempSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import type { HookEvent } from "../source/hook/event.ts";
import { listenForCodewhaleHooks } from "../source/hook/server.ts";
import { SessionTracker } from "../source/session/tracker.ts";
import { hookBody, inputOf } from "./body.ts";
import { RecordingHost } from "./host.ts";

const typeOfAForm = "application/x-www-form-urlencoded";

class Scene {
  readonly root = mkdtempSync("/tmp/blossom");
  readonly socketPath = join(this.root, "codewhale", "socket");
  readonly observed: HookEvent[] = [];
  #stopListening: (() => void) | undefined;

  async listen(observe: (event: HookEvent) => void = (event) => this.observed.push(event)) {
    this.#stopListening = await listenForCodewhaleHooks({ observe }, this.socketPath);
  }

  post(fields: Record<string, string>, headers: Record<string, string> = {}): Promise<Response> {
    return this.postText(new URLSearchParams(fields).toString(), {
      "Content-Type": typeOfAForm,
      ...headers,
    });
  }

  postText(body: string, headers: Record<string, string> = {}): Promise<Response> {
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
  const names = ["message_submit", "tool_call_before", "waiting_for_user", "turn_end"];

  for (const name of names) {
    const response = await scene.post(hookBody("first", name));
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
    await scene.post(hookBody("first", "turn_end"), { "Blossom-Process": header });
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
  const bodies: [string, Record<string, string>][] = [
    ["", { "Content-Type": typeOfAForm }],
    ["session=first", { "Content-Type": typeOfAForm }],
    ["event=turn_end", { "Content-Type": typeOfAForm }],
    [new URLSearchParams(hookBody("first", "turn_end")).toString(), {}],
    [JSON.stringify([hookBody("first", "turn_end")]), { "Content-Type": "application/json" }],
  ];

  for (const [body, headers] of bodies) {
    const response = await scene.postText(body, headers);
    expect(response.status).toBe(200);
    expect(await response.text()).toBe("");
  }
  await scene.post(hookBody("second", "turn_end"));
  await until(() => scene.observed.length > 0);

  expect(scene.observed.map((event) => event.sessionIdentifier)).toEqual(["second"]);
});

test("an observer that fails still leaves the hook an empty answer", async () => {
  const scene = openScene();
  await scene.listen(() => {
    throw new Error("the observer failed");
  });

  const response = await scene.post(hookBody("first", "turn_end"));

  expect(response.status).toBe(200);
  expect(await response.text()).toBe("");
});

test("a session goes from its message to closed through the socket, with no request", async () => {
  const scene = openScene();
  const host = new RecordingHost();
  const tracker = new SessionTracker(host, "codewhale", () => true);
  await scene.listen((event) => tracker.observe(event));
  const call = { tool: "bash", call: "call-1" };
  const bodies = [
    hookBody("first", "message_submit", { message: "hi" }),
    hookBody("first", "session_busy"),
    hookBody("first", "tool_call_before", { ...call, arguments: '{"command":"ls"}' }),
    hookBody("first", "waiting_for_user", inputOf({ reason: "approval" })),
    hookBody("first", "session_busy"),
    hookBody("first", "tool_call_after", { ...call, success: "true" }),
    hookBody("first", "turn_end", inputOf({ status: "completed" })),
    hookBody("first", "session_idle", inputOf({ last_turn_status: "completed" })),
    hookBody("first", "session_end"),
  ];

  for (const body of bodies) {
    await scene.post(body);
  }
  await until(() => host.calls.includes("closed first"));

  expect(host.calls).toEqual([
    "started first codewhale",
    "requires_action first",
    "working first",
    "completed first",
    "closed first",
  ]);
});
