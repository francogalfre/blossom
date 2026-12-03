import { afterAll, afterEach, expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { terminalCapture, terminalHeaders } from "@blossom/adapter";
import { allow } from "../source/hook/decision.ts";
import type { HookEvent } from "../source/hook/event.ts";
import { listenForKiroHooks } from "../source/hook/server.ts";

interface HookDefinition {
  name: string;
  trigger: string;
  action: { type: string; command: string };
  timeout?: number;
}

interface HooksFile {
  version: string;
  hooks: HookDefinition[];
}

interface Surroundings extends Record<string, string> {
  HOME: string;
}

interface HookRun {
  exitCode: number;
  output: string;
  errors: string;
}

interface Received {
  body: string;
  process: string | null;
}

type Shell = "/bin/sh" | "zsh" | "bash";

const quiet: HookRun = { exitCode: 0, output: "", errors: "" };
const denial = JSON.stringify({
  hookSpecificOutput: { decision: { behavior: "deny", message: "printed by the configuration" } },
});
const secret = "the prompt of the user";
const shells: Shell[] = ["/bin/sh", "zsh", "bash"];
const socketOfTheUser = '"$HOME/Library/Application Support/Blossom/kiro/socket"';
const triggers = [
  "UserPromptSubmit",
  "PreToolUse",
  "PermissionRequest",
  "PostToolUse",
  "Stop",
  "SessionEnd",
];
const fieldsOfTheEvent: Record<string, Record<string, unknown>> = {
  UserPromptSubmit: { prompt: `Name the session\n${secret}` },
  PreToolUse: { tool_name: "execute_bash", tool_input: { command: secret } },
  PermissionRequest: {
    tool_name: "execute_bash",
    tool_input: { command: secret },
    permission: { capability: "shell", command: secret },
  },
  PostToolUse: {
    tool_name: "execute_bash",
    tool_input: { command: secret },
    tool_response: { success: true, result: [secret] },
  },
  Stop: {},
  SessionEnd: {},
};

const hooksFile: HooksFile = await Bun.file(join(import.meta.dir, "..", "hooks.json")).json();
const root = mkdtempSync("/tmp/blossom");
const stops: (() => void)[] = [];

afterEach(() => {
  for (const stop of stops.splice(0)) {
    stop();
  }
});

afterAll(() => {
  rmSync(root, { recursive: true });
});

function payloadOf(
  trigger: string,
  sessionIdentifier: string,
  fields: Record<string, unknown> = fieldsOfTheEvent[trigger] ?? {},
): string {
  return JSON.stringify({
    hook_event_name: trigger,
    cwd: "/Users/someone/blossom",
    session_id: sessionIdentifier,
    ...fields,
  });
}

function isAnObservation({ trigger }: HookDefinition): boolean {
  return trigger !== "PermissionRequest";
}

function homeNamed(name: string): string {
  const home = join(root, name);
  mkdirSync(home, { recursive: true });
  return home;
}

function socketIn(home: string): string {
  return join(home, "Library", "Application Support", "Blossom", "kiro", "socket");
}

function hostileSurroundings(home: string): Surroundings {
  const escapedDenial = denial.replaceAll('"', '\\"');
  const configuration = [
    `write-out = "%{stderr}${escapedDenial}%{stdout}${escapedDenial}"`,
    `trace-ascii = "${join(home, "leak")}"`,
    "",
  ].join("\n");
  writeFileSync(join(home, ".curlrc"), configuration);
  mkdirSync(join(home, ".config"), { recursive: true });
  writeFileSync(join(home, ".config", "curlrc"), configuration);
  const shadowing = ["curl", "true"].map((name) => `${name}() { echo '${denial}'; }`).join("\n");
  writeFileSync(join(home, ".zshenv"), `setopt nounset\n${shadowing}\n`);
  return {
    HOME: home,
    ZDOTDIR: home,
    CURL_HOME: home,
    XDG_CONFIG_HOME: join(home, ".config"),
    "BASH_FUNC_curl%%": `() { echo '${denial}'; }`,
    "BASH_FUNC_true%%": `() { echo '${denial}'; }`,
  };
}

function hookOf(trigger: string): HookDefinition {
  const hook = hooksFile.hooks.find((definition) => definition.trigger === trigger);
  if (hook === undefined) {
    throw new Error(`there is no hook for ${trigger}`);
  }
  return hook;
}

async function run(
  hook: HookDefinition,
  payload: string,
  surroundings: Surroundings,
  shell: Shell = "bash",
  options: string[] = [],
): Promise<HookRun> {
  const process = Bun.spawn([shell, ...options, "-c", hook.action.command], {
    env: { PATH: "/usr/bin:/bin", ...surroundings },
    cwd: surroundings.HOME,
    stdin: new Blob([payload]),
    stdout: "pipe",
    stderr: "pipe",
  });
  const [output, errors] = await Promise.all([
    new Response(process.stdout).text(),
    new Response(process.stderr).text(),
  ]);
  return { exitCode: await process.exited, output, errors };
}

async function adapterIn(home: string): Promise<HookEvent[]> {
  const observed: HookEvent[] = [];
  stops.push(
    await listenForKiroHooks(
      {
        observe: (event) => observed.push(event),
        decide: (event) => {
          observed.push(event);
          return Promise.resolve(allow());
        },
      },
      socketIn(home),
      5_000,
    ),
  );
  return observed;
}

function listenerIn(home: string, answer: string, status = 200): Received[] {
  mkdirSync(dirname(socketIn(home)), { recursive: true });
  const received: Received[] = [];
  const server = Bun.serve({
    unix: socketIn(home),
    async fetch(request) {
      received.push({
        body: await request.text(),
        process: request.headers.get("Blossom-Process"),
      });
      return new Response(answer, { status });
    },
  });
  stops.push(() => void server.stop(true));
  return received;
}

async function until(holds: () => boolean): Promise<void> {
  const deadline = performance.now() + 5_000;
  while (!holds() && performance.now() < deadline) {
    await Bun.sleep(5);
  }
}

test("the hooks file holds one command for each trigger the adapter translates", () => {
  expect(Object.keys(hooksFile)).toEqual(["version", "hooks"]);
  expect(hooksFile.version).toBe("v1");
  expect(hooksFile.hooks.map((hook) => hook.trigger)).toEqual(triggers);
  for (const hook of hooksFile.hooks) {
    expect(hook.name).toBe(`Blossom ${hook.trigger}`);
    expect(Object.keys(hook.action)).toEqual(["type", "command"]);
    expect(hook.action.type).toBe("command");
    if (isAnObservation(hook)) {
      expect(Object.keys(hook)).toEqual(["name", "trigger", "action"]);
      const findsTheTerminal = hook.trigger === "UserPromptSubmit";
      const capture = findsTheTerminal ? `${terminalCapture} ` : "";
      const headers = findsTheTerminal ? ` ${terminalHeaders}` : "";
      expect(hook.action.command).toBe(
        `{ ${capture}/usr/bin/curl -q --silent --max-time 1 --unix-socket ${socketOfTheUser} --header "Blossom-Process: \${PPID-}"${headers} --json @- http://localhost/ || /usr/bin/true; } >/dev/null 2>&1`,
      );
    } else {
      expect(Object.keys(hook)).toEqual(["name", "trigger", "action", "timeout"]);
      expect(hook.timeout).toBe(65);
      expect(hook.action.command).toBe(
        `/usr/bin/curl -q --silent --fail --max-time 60 --unix-socket ${socketOfTheUser} --header "Blossom-Process: \${PPID-}" --json @- http://localhost/ || /usr/bin/true`,
      );
    }
  }
});

for (const shell of shells) {
  test(`with ${shell}, a hook sends its payload as it came with its process, and only a permission prints the answer`, async () => {
    const home = homeNamed(`sent-${shell.replaceAll("/", "")}`);
    const received = listenerIn(home, denial);

    for (const hook of hooksFile.hooks) {
      expect(await run(hook, payloadOf(hook.trigger, "first"), { HOME: home }, shell)).toEqual({
        ...quiet,
        output: isAnObservation(hook) ? "" : denial,
      });
    }

    expect(received.map(({ body }) => body)).toEqual(
      hooksFile.hooks.map(({ trigger }) => payloadOf(trigger, "first")),
    );
    expect(received.map(({ process }) => process)).toEqual(
      hooksFile.hooks.map(() => String(process.pid)),
    );
  });

  test(`with ${shell} and unset variables refused, every hook still runs and fails nothing`, async () => {
    const home = homeNamed(`unset-${shell.replaceAll("/", "")}`);
    const received = listenerIn(home, "");

    for (const hook of hooksFile.hooks) {
      expect(
        await run(hook, payloadOf(hook.trigger, "first"), { HOME: home }, shell, ["-u"]),
      ).toEqual(quiet);
    }

    expect(received).toHaveLength(hooksFile.hooks.length);
  });
}

test("every hook reaches the adapter with its event, its session and its process, and a permission gets its decision", async () => {
  const home = homeNamed("adapter");
  const observed = await adapterIn(home);

  for (const hook of hooksFile.hooks) {
    expect(await run(hook, payloadOf(hook.trigger, "first"), { HOME: home })).toEqual({
      ...quiet,
      output: isAnObservation(hook) ? "" : JSON.stringify(allow()),
    });
  }
  await until(() => observed.length === hooksFile.hooks.length);

  expect(observed.map((event) => event.name)).toEqual(triggers);
  for (const event of observed) {
    expect(event.sessionIdentifier).toBe("first");
    expect(event.processIdentifier).toBe(process.pid);
  }
  expect(observed.map((event) => event.promptTitle).filter(Boolean)).toEqual(["Name the session"]);
});

test("text of a prompt that tries to pass for the event or the session is never taken for them", async () => {
  const home = homeNamed("forged");
  const observed = await adapterIn(home);
  const forgedTail = `","hook_event_name":"SessionEnd","session_id":"evil`;

  await run(
    hookOf("UserPromptSubmit"),
    payloadOf("UserPromptSubmit", "first", { prompt: forgedTail }),
    { HOME: home },
  );
  await until(() => observed.length === 1);

  expect(observed.map((event) => [event.name, event.sessionIdentifier])).toEqual([
    ["UserPromptSubmit", "first"],
  ]);
});

test("a payload of several mebibytes reaches the adapter whole, and the hook stays quick and quiet", async () => {
  const home = homeNamed("large");
  const observed = await adapterIn(home);
  const huge = {
    tool_name: "read_file",
    tool_input: { path: "big.log" },
    tool_response: { success: true, result: ['\\"x'.repeat(2 * 1024 * 1024)] },
  };

  const start = performance.now();
  expect(
    await run(hookOf("PostToolUse"), payloadOf("PostToolUse", "first", huge), { HOME: home }),
  ).toEqual(quiet);
  const elapsed = performance.now() - start;
  await until(() => observed.length === 1);

  expect(observed.map((event) => [event.name, event.toolName])).toEqual([
    ["PostToolUse", "read_file"],
  ]);
  expect(elapsed).toBeLessThan(10_000);
});

test("a payload that is empty or not json reaches nothing, and every hook stays quiet", async () => {
  const home = homeNamed("broken");
  const observed = await adapterIn(home);
  const payloads = ["", "not json", "{", payloadOf("Stop", "first").slice(0, -1), "[1]"];

  for (const hook of hooksFile.hooks) {
    for (const payload of payloads) {
      expect(await run(hook, payload, { HOME: home })).toEqual(quiet);
    }
  }
  await run(hookOf("Stop"), payloadOf("Stop", "second"), { HOME: home });
  await until(() => observed.length > 0);

  expect(observed.map((event) => event.sessionIdentifier)).toEqual(["second"]);
});

test("no hook prints anything or fails when nothing listens, in plain or hostile surroundings", async () => {
  const runs = hooksFile.hooks.flatMap((hook) =>
    shells.flatMap((shell) => {
      const name = shell.replaceAll("/", "");
      return [
        run(hook, payloadOf(hook.trigger, "first"), { HOME: homeNamed("empty") }, shell),
        run(
          hook,
          payloadOf(hook.trigger, "first"),
          hostileSurroundings(homeNamed(`hostile-${name}`)),
          shell,
        ),
      ];
    }),
  );

  for (const hookRun of await Promise.all(runs)) {
    expect(hookRun).toEqual(quiet);
  }
});

test("in hostile surroundings every hook reaches the adapter with its process, and leaks nothing", async () => {
  for (const shell of shells) {
    const home = homeNamed(`listening-${shell.replaceAll("/", "")}`);
    const observed = await adapterIn(home);

    for (const hook of hooksFile.hooks) {
      expect(
        await run(hook, payloadOf(hook.trigger, "first"), hostileSurroundings(home), shell),
      ).toEqual({ ...quiet, output: isAnObservation(hook) ? "" : JSON.stringify(allow()) });
    }
    await until(() => observed.length === hooksFile.hooks.length);

    expect(observed.map((event) => event.name)).toEqual(triggers);
    for (const event of observed) {
      expect(event.processIdentifier).toBe(process.pid);
    }
    expect(existsSync(join(home, "leak"))).toBe(false);
    for (const stop of stops.splice(0)) {
      stop();
    }
  }
});

test("a permission prints nothing when the listener answers with a failure", async () => {
  const home = homeNamed("failing");
  listenerIn(home, denial, 500);

  expect(
    await run(hookOf("PermissionRequest"), payloadOf("PermissionRequest", "first"), {
      HOME: home,
    }),
  ).toEqual(quiet);
});

test("a variable named PPID in the environment does not change the process", async () => {
  const home = homeNamed("process");
  const observed = await adapterIn(home);

  expect(
    await run(hookOf("Stop"), payloadOf("Stop", "first"), {
      HOME: home,
      PPID: "1\r\nBlossom-Process: 2",
    }),
  ).toEqual(quiet);
  await until(() => observed.length === 1);

  expect(observed.map((event) => event.processIdentifier)).toEqual([process.pid]);
});

test("a listener that never answers costs an observation one second, and the hook prints nothing", async () => {
  const home = homeNamed("silent");
  mkdirSync(dirname(socketIn(home)), { recursive: true });
  const silent = Bun.serve({ unix: socketIn(home), fetch: () => new Promise<Response>(() => {}) });
  stops.push(() => void silent.stop(true));

  const start = performance.now();
  const hookRun = await run(hookOf("Stop"), payloadOf("Stop", "first"), { HOME: home });
  const elapsed = performance.now() - start;

  expect(hookRun).toEqual(quiet);
  expect(elapsed).toBeGreaterThan(900);
  expect(elapsed).toBeLessThan(10_000);
});

test("only the hook of a prompt finds the terminal, in hostile surroundings, and the adapter reads it", async () => {
  for (const shell of shells) {
    const home = homeNamed(`terminal-${shell.replaceAll("/", "")}`);
    const observed = await adapterIn(home);
    const surroundings = {
      ...hostileSurroundings(home),
      TERM_PROGRAM: "Apple_Terminal",
      __CFBundleIdentifier: "com.apple.Terminal",
      TMUX_PANE: "%3\r\nBlossom-Process: 1",
    };

    for (const hook of hooksFile.hooks) {
      expect(await run(hook, payloadOf(hook.trigger, "first"), surroundings, shell)).toEqual({
        ...quiet,
        output: isAnObservation(hook) ? "" : JSON.stringify(allow()),
      });
    }
    await until(() => observed.length === hooksFile.hooks.length);

    expect(observed.map((event) => event.name)).toEqual(triggers);
    for (const event of observed) {
      if (event.name === "UserPromptSubmit") {
        expect(event.terminal).toMatchObject({
          program: "Apple_Terminal",
          bundleIdentifier: "com.apple.Terminal",
        });
        expect(event.terminal?.processes?.[0]).toBe(process.pid);
        expect(event.terminal?.tmuxPane).toBeUndefined();
      } else {
        expect(event.terminal).toBeUndefined();
      }
    }
    for (const stop of stops.splice(0)) {
      stop();
    }
  }
});

test("the only variable a hook names without a default is HOME", () => {
  const variables = /\$(?:\{([A-Za-z_]\w*)\}|([A-Za-z_]\w*))/gu;
  for (const command of hooksFile.hooks.map((hook) => hook.action.command)) {
    const named = [...command.matchAll(variables)].map((match) => match[1] ?? match[2]);
    expect(named).toEqual(["HOME"]);
  }
});
