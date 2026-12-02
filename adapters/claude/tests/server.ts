import { afterEach, expect, spyOn, test } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { allow, type HookDecision } from "../source/hook/decision.ts";
import type { HookEvent } from "../source/hook/event.ts";
import { listenForClaudeCodeHooks } from "../source/hook/server.ts";
import { SessionTracker } from "../source/session/tracker.ts";
import { Clock } from "./clock.ts";
import { RecordingHost } from "./host.ts";
import { hook } from "./payload.ts";

interface Listener {
  observe(event: HookEvent): void;
  decide(event: HookEvent, abandoned: AbortSignal): Promise<HookDecision | undefined>;
}

const longerThanAnyTest = 75_000;
const observations = [
  "SessionStart",
  "UserPromptSubmit",
  "PreToolUse",
  "PostToolUse",
  "PostToolUseFailure",
  "PostToolBatch",
  "Notification",
  "SubagentStart",
  "SubagentStop",
  "Stop",
  "StopFailure",
  "SessionEnd",
];
const permission = hook("first", "PermissionRequest", {
  tool_name: "Bash",
  tool_input: { command: "touch probe.txt" },
});

class Scene {
  readonly root = mkdtempSync("/tmp/blossom");
  readonly socketPath = join(this.root, "claude", "socket");
  #stopListening: (() => void) | undefined;

  async listen(listener: Listener, millisecondsAHookIsHeld = longerThanAnyTest): Promise<void> {
    this.#stopListening = await listenForClaudeCodeHooks(
      listener,
      this.socketPath,
      millisecondsAHookIsHeld,
    );
  }

  post(
    body: string,
    signal: AbortSignal | null = null,
    headers: Record<string, string> = {},
  ): Promise<Response> {
    return fetch("http://localhost/", {
      unix: this.socketPath,
      method: "POST",
      body,
      signal,
      headers,
    });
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

test("a permission is answered with the decision of the listener", async () => {
  const scene = openScene();
  await scene.listen({ observe: () => {}, decide: () => Promise.resolve(allow()) });
  const response = await scene.post(JSON.stringify(permission));

  expect(response.status).toBe(200);
  expect(await response.json()).toEqual(allow());
});

test("an observation is answered with nothing, whatever the listener would decide", async () => {
  const scene = openScene();
  const observed: string[] = [];
  let decisions = 0;
  await scene.listen({
    observe: (event) => {
      observed.push(event.name);
    },
    decide: () => {
      decisions += 1;
      return Promise.resolve(allow());
    },
  });

  for (const eventName of observations) {
    const response = await scene.post(JSON.stringify(hook("first", eventName)));

    expect(response.status).toBe(200);
    expect(await response.text()).toBe("");
  }
  await until(() => observed.length === observations.length);
  expect(observed).toEqual(observations);
  expect(decisions).toBe(0);
});

test("an event carries the process its hook names, when that is a positive integer", async () => {
  const scene = openScene();
  const processIdentifiers: (number | undefined)[] = [];
  const remember = (event: HookEvent): void => {
    processIdentifiers.push(event.processIdentifier);
  };
  await scene.listen({
    observe: remember,
    decide: (event) => {
      remember(event);
      return Promise.resolve(undefined);
    },
  });
  const named = ["4821", "1", "0", "-4821", "48.21", "4821 4822", "0x12d5", "1e3", "04821", ""];
  const tooLargeToBeExact = "9007199254740993";

  await scene.post(JSON.stringify(permission), null, { "Blossom-Process": "77" });
  await scene.post(JSON.stringify(hook("first", "Stop")));
  for (const name of [...named, tooLargeToBeExact]) {
    await scene.post(JSON.stringify(hook("first", "Stop")), null, { "Blossom-Process": name });
  }
  await until(() => processIdentifiers.length === named.length + 3);

  expect(processIdentifiers.slice(0, 4)).toEqual([77, undefined, 4821, 1]);
  expect(processIdentifiers.slice(4)).toEqual(named.slice(2).map(() => undefined));
});

test("a body that is no hook is answered with nothing", async () => {
  const scene = openScene();
  const reported = spyOn(console, "error").mockImplementation(() => {});
  await scene.listen({ observe: () => {}, decide: () => Promise.resolve(allow()) });

  for (const body of ["not json", "{}", '"PermissionRequest"', ""]) {
    const response = await scene.post(body);

    expect(response.status).toBe(200);
    expect(await response.text()).toBe("");
  }
  reported.mockRestore();
});

test("a permission without the transcript claude code sends is answered with nothing at once", async () => {
  const scene = openScene();
  const heard: string[] = [];
  await scene.listen({
    observe: (event) => {
      heard.push(event.name);
    },
    decide: (event) => {
      heard.push(event.name);
      return Promise.resolve(allow());
    },
  });
  const withoutATranscript = [
    {
      hook_event_name: "PermissionRequest",
      session_id: "first",
      prompt_id: "prompt",
      tool_name: "exec",
      tool_input: { command: "touch probe.txt" },
    },
    { ...permission, transcript_path: null },
  ];

  for (const body of withoutATranscript) {
    const response = await scene.post(JSON.stringify(body));

    expect(response.status).toBe(200);
    expect(await response.text()).toBe("");
  }
  expect(heard).toEqual([]);
});

test("a listener that fails answers with nothing and reports it", async () => {
  const scene = openScene();
  const reported = spyOn(console, "error").mockImplementation(() => {});
  await scene.listen({
    observe: () => {
      throw new Error("cannot observe");
    },
    decide: () => Promise.reject(new Error("cannot decide")),
  });

  for (const payload of [permission, hook("first", "PreToolUse")]) {
    const response = await scene.post(JSON.stringify(payload));

    expect(response.status).toBe(200);
    expect(await response.text()).toBe("");
  }
  await until(() => reported.mock.calls.length === 2);
  expect(reported.mock.calls.map(([line]) => String(line))).toEqual([
    "claude adapter: a hook could not be handled. Error: cannot decide",
    "claude adapter: a hook could not be handled. Error: cannot observe",
  ]);
  reported.mockRestore();
});

test("a client that closes the connection withdraws its request", async () => {
  const scene = openScene();
  const abandonments: AbortSignal[] = [];
  await scene.listen({
    observe: () => {},
    decide: (_event, abandoned) => {
      abandonments.push(abandoned);
      return new Promise(() => {});
    },
  });
  const client = new AbortController();
  const response = scene.post(JSON.stringify(permission), client.signal);
  await until(() => abandonments.length === 1);

  expect(abandonments[0]?.aborted).toBe(false);

  client.abort();

  await expect(response).rejects.toThrow();
  await until(() => abandonments[0]?.aborted === true);
});

test("a request nobody answers gets no decision and is withdrawn once the adapter stops holding it", async () => {
  const scene = openScene();
  const host = new RecordingHost();
  let withdrawals = 0;
  await scene.listen(
    new SessionTracker(host, "claude", () => true, 1_000, new Clock().runAfter),
    50,
  );
  const sent = performance.now();
  const response = scene.post(JSON.stringify(permission));
  await until(() => host.raised.length === 1);
  host.raised[0]?.withdrawal?.addEventListener("abort", () => {
    withdrawals += 1;
  });
  const answered = await response;

  expect(performance.now() - sent).toBeGreaterThanOrEqual(45);
  expect(answered.status).toBe(200);
  expect(await answered.text()).toBe("");

  await Bun.sleep(100);

  expect(host.raised.length).toBe(1);
  expect(host.withdrawn()).toEqual([true]);
  expect(withdrawals).toBe(1);
});
