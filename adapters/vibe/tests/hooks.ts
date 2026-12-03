import { afterAll, afterEach, expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { terminalCapture, terminalHeaders } from "@blossom/adapter";
import type { HookEvent } from "../source/hook/event.ts";
import { listenForVibeHooks } from "../source/hook/server.ts";
import { payloadOf } from "./body.ts";

interface HookEntry {
  name: string;
  type: string;
  command: string;
}

interface HookCommand {
  eventName: string;
  command: string;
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
const denial = JSON.stringify({ decision: "deny", reason: "printed by the configuration" });
const secret = "the prompt of the user";
const shells: Shell[] = ["/bin/sh", "zsh", "bash"];
const eventOfAPrompt = "pre_agent";
const socketOfTheUser = '"$HOME/Library/Application Support/Blossom/vibe/socket"';
const variablesNamedWithoutADefault = /\$(?:\{([A-Za-z_]\w*)\}|([A-Za-z_]\w*))/gu;
const fieldsOfTheEvent: Record<string, Record<string, unknown>> = {
  pre_agent: { agent_name: "main", turn_id: "turn-1", prompt: `Name the session\n${secret}` },
  pre_tool: {
    tool_name: "file_system.bash",
    tool_call_id: "call-1",
    tool_input: { command: secret, timeout: 120 },
  },
  post_tool: {
    tool_name: "file_system.bash",
    tool_call_id: "call-1",
    tool_input: { command: secret },
    tool_status: "success",
    tool_output: { stdout: secret, returncode: 0 },
    tool_output_text: secret,
    tool_error: null,
    duration_ms: 0,
  },
  pre_llm: { agent_name: "main", turn_id: "turn-1", model: "devstral" },
  notification: {
    notification_type: "approval_requested",
    message: "Vibe needs your approval to run bash",
    agent_name: "main",
    tool_name: "file_system.bash",
  },
  post_agent: { agent_name: "main", turn_id: "turn-1", response_text: secret },
  session_end: { reason: "exit" },
};

const hooksFile = Bun.TOML.parse(
  await Bun.file(join(import.meta.dir, "..", "hooks.toml")).text(),
) as { hooks: HookEntry[] };
const commands: HookCommand[] = hooksFile.hooks.map(({ type, command }) => ({
  eventName: type,
  command,
}));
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

function payload(eventName: string, sessionIdentifier: string): string {
  return JSON.stringify(payloadOf(sessionIdentifier, eventName, fieldsOfTheEvent[eventName]));
}

function homeNamed(name: string): string {
  const home = join(root, name);
  mkdirSync(home, { recursive: true });
  return home;
}

function socketIn(home: string): string {
  return join(home, "Library", "Application Support", "Blossom", "vibe", "socket");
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
  const shadowing = ["curl", "printf", "cat", "true", "ps"]
    .map((name) => `${name}() { echo '${denial}'; }`)
    .join("\n");
  writeFileSync(join(home, ".zshenv"), `setopt nounset\n${shadowing}\n`);
  return {
    HOME: home,
    ZDOTDIR: home,
    CURL_HOME: home,
    XDG_CONFIG_HOME: join(home, ".config"),
    "BASH_FUNC_curl%%": `() { echo '${denial}'; }`,
    "BASH_FUNC_printf%%": `() { echo '${denial}'; }`,
    "BASH_FUNC_cat%%": `() { echo '${denial}'; }`,
    "BASH_FUNC_true%%": `() { echo '${denial}'; }`,
    "BASH_FUNC_ps%%": `() { echo '${denial}'; }`,
  };
}

function hookOf(eventName: string): HookCommand {
  const hook = commands.find((command) => command.eventName === eventName);
  if (hook === undefined) {
    throw new Error(`there is no hook for ${eventName}`);
  }
  return hook;
}

async function run(
  { command }: HookCommand,
  input: string,
  surroundings: Surroundings,
  shell: Shell = "/bin/sh",
  options: string[] = [],
): Promise<HookRun> {
  const process = Bun.spawn([shell, ...options, "-c", command], {
    env: { PATH: "/usr/bin:/bin", ...surroundings },
    cwd: surroundings.HOME,
    stdin: new Blob([input]),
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
    await listenForVibeHooks({ observe: (event) => observed.push(event) }, socketIn(home)),
  );
  return observed;
}

function listenerIn(home: string, answer: string): Received[] {
  mkdirSync(dirname(socketIn(home)), { recursive: true });
  const received: Received[] = [];
  const server = Bun.serve({
    unix: socketIn(home),
    async fetch(request) {
      received.push({
        body: await request.text(),
        process: request.headers.get("Blossom-Process"),
      });
      return new Response(answer);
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

test("the template holds the seven types the adapter translates, a name, a type and a command each", () => {
  expect(Object.keys(hooksFile)).toEqual(["hooks"]);
  expect(commands.map(({ eventName }) => eventName)).toEqual([
    "pre_agent",
    "pre_tool",
    "post_tool",
    "pre_llm",
    "notification",
    "post_agent",
    "session_end",
  ]);
  for (const entry of hooksFile.hooks) {
    const isAPrompt = entry.type === eventOfAPrompt;
    const capture = isAPrompt ? `${terminalCapture} ` : "";
    const headers = isAPrompt ? ` ${terminalHeaders}` : "";
    expect(Object.keys(entry)).toEqual(["name", "type", "command"]);
    expect(entry.name).toBe(`blossom-${entry.type.replaceAll("_", "-")}`);
    expect(entry.command).toBe(
      `{ ${capture}{ /usr/bin/printf '{"event":"${entry.type}","payload":'; /bin/cat; /usr/bin/printf '}'; } | /usr/bin/curl -q --silent --max-time 1 --unix-socket ${socketOfTheUser} --header "Blossom-Process: \${PPID-}"${headers} --json @- http://localhost/ || /usr/bin/true; } >/dev/null 2>&1`,
    );
  }
});

test("the only variable a hook names without a default is HOME", () => {
  for (const { command } of commands) {
    const named = [...command.matchAll(variablesNamedWithoutADefault)].map(
      (match) => match[1] ?? match[2],
    );
    expect(named).toEqual(["HOME"]);
  }
});

for (const shell of shells) {
  test(`with ${shell}, a hook sends the event it is installed on and the payload as it came, with its process`, async () => {
    const home = homeNamed(`sent-${shell.replaceAll("/", "")}`);
    const received = listenerIn(home, "");

    for (const hook of commands) {
      expect(await run(hook, payload(hook.eventName, "first"), { HOME: home }, shell)).toEqual(
        quiet,
      );
    }

    expect(received.map(({ body }) => JSON.parse(body))).toEqual(
      commands.map(({ eventName }) => ({
        event: eventName,
        payload: JSON.parse(payload(eventName, "first")),
      })),
    );
    expect(received.map(({ process }) => process)).toEqual(commands.map(() => String(process.pid)));
  });

  test(`with ${shell} and unset variables refused, every hook still runs and prints nothing`, async () => {
    const home = homeNamed(`unset-${shell.replaceAll("/", "")}`);
    const received = listenerIn(home, "");

    for (const hook of commands) {
      expect(
        await run(hook, payload(hook.eventName, "first"), { HOME: home }, shell, ["-u"]),
      ).toEqual(quiet);
    }

    expect(received).toHaveLength(commands.length);
  });
}

test("every hook reaches the adapter with the event it is installed on, its session and its process", async () => {
  const home = homeNamed("adapter");
  const observed = await adapterIn(home);

  for (const hook of commands) {
    expect(await run(hook, payload(hook.eventName, "first"), { HOME: home })).toEqual(quiet);
  }
  await until(() => observed.length === commands.length);

  expect(observed.map((event) => event.name)).toEqual(commands.map(({ eventName }) => eventName));
  for (const event of observed) {
    expect(event.sessionIdentifier).toBe("first");
    expect(event.processIdentifier).toBe(process.pid);
  }
  expect(JSON.stringify(observed)).not.toContain(secret);
});

test("the hook of a prompt finds the terminal, and no other hook does", async () => {
  const home = homeNamed("terminal");
  const observed = await adapterIn(home);
  const terminal = {
    TERM_PROGRAM: "Apple_Terminal",
    __CFBundleIdentifier: "com.apple.Terminal",
    TMUX_PANE: "%3\r\nBlossom-Process: 1",
  };

  for (const shell of shells) {
    for (const hook of commands) {
      expect(
        await run(
          hook,
          payload(hook.eventName, "first"),
          { ...hostileSurroundings(home), ...terminal },
          shell,
        ),
      ).toEqual(quiet);
    }
  }
  await until(() => observed.length === shells.length * commands.length);

  expect(observed).toHaveLength(shells.length * commands.length);
  for (const event of observed) {
    if (event.name === eventOfAPrompt) {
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
});

test("text of the prompt that tries to pass for the event or the session is never taken for them", async () => {
  const home = homeNamed("forged");
  const observed = await adapterIn(home);
  const forgedTail = `","event":"session_end","payload":{"session_id":"evil"}}`;

  await run(
    hookOf("pre_agent"),
    JSON.stringify(payloadOf("first", "pre_agent", { prompt: forgedTail })),
    { HOME: home },
  );
  await run(
    hookOf("pre_tool"),
    JSON.stringify(
      payloadOf("first", "pre_tool", {
        tool_name: "file_system.bash",
        tool_input: { event: "session_end", session_id: "evil" },
      }),
    ),
    { HOME: home },
  );
  await until(() => observed.length === 2);

  expect(observed.map((event) => [event.name, event.sessionIdentifier])).toEqual([
    ["pre_agent", "first"],
    ["pre_tool", "first"],
  ]);
});

test("a payload of several mebibytes reaches the adapter whole, and the hook stays quick and quiet", async () => {
  const home = homeNamed("large");
  const observed = await adapterIn(home);
  const huge = payloadOf("first", "post_tool", {
    tool_name: "file_system.read_file",
    tool_call_id: "call-1",
    tool_input: { file_path: "big.log" },
    tool_output_text: '\\"x'.repeat(2 * 1024 * 1024),
  });

  const start = performance.now();
  expect(await run(hookOf("post_tool"), JSON.stringify(huge), { HOME: home })).toEqual(quiet);
  const elapsed = performance.now() - start;
  await until(() => observed.length === 1);

  expect(observed.map((event) => [event.name, event.toolName])).toEqual([
    ["post_tool", "file_system.read_file"],
  ]);
  expect(elapsed).toBeLessThan(10_000);
});

test("a payload that is empty or not json reaches nothing, and the hook stays quiet", async () => {
  const home = homeNamed("broken");
  const observed = await adapterIn(home);
  const inputs = ["", "not json", "{", payload("post_agent", "first").slice(0, -1), "[1]"];

  for (const input of inputs) {
    expect(await run(hookOf("post_agent"), input, { HOME: home })).toEqual(quiet);
  }
  await run(hookOf("post_agent"), payload("post_agent", "second"), { HOME: home });
  await until(() => observed.length > 0);

  expect(observed.map((event) => event.sessionIdentifier)).toEqual(["second"]);
});

test("no hook prints anything or fails when nothing listens, in plain or hostile surroundings", async () => {
  const runs = commands.flatMap((hook) =>
    shells.flatMap((shell) => {
      const name = shell.replaceAll("/", "");
      return [
        run(hook, payload(hook.eventName, "first"), { HOME: homeNamed("empty") }, shell),
        run(
          hook,
          payload(hook.eventName, "first"),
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

    for (const hook of commands) {
      expect(
        await run(hook, payload(hook.eventName, "first"), hostileSurroundings(home), shell),
      ).toEqual(quiet);
    }
    await until(() => observed.length === commands.length);

    expect(observed.map((event) => event.name)).toEqual(commands.map(({ eventName }) => eventName));
    for (const event of observed) {
      expect(event.processIdentifier).toBe(process.pid);
    }
    expect(existsSync(join(home, "leak"))).toBe(false);
    for (const stop of stops.splice(0)) {
      stop();
    }
  }
});

test("what a listener answers is never printed, so nothing in its place can decide", async () => {
  const home = homeNamed("squatted");
  listenerIn(home, denial);
  const hook = hookOf("pre_tool");
  const printing = { ...hook, command: hook.command.replace(" >/dev/null 2>&1", "") };

  expect(await run(printing, payload("pre_tool", "first"), { HOME: home })).toEqual({
    ...quiet,
    output: denial,
  });
  for (const command of commands) {
    expect(await run(command, payload(command.eventName, "first"), { HOME: home })).toEqual(quiet);
  }
});

test("a variable named PPID in the environment does not change the process", async () => {
  const home = homeNamed("process");
  const observed = await adapterIn(home);

  expect(
    await run(hookOf("post_agent"), payload("post_agent", "first"), {
      HOME: home,
      PPID: "1\r\nBlossom-Process: 2",
    }),
  ).toEqual(quiet);
  await until(() => observed.length === 1);

  expect(observed.map((event) => event.processIdentifier)).toEqual([process.pid]);
});

test("a listener that never answers costs a hook one second, and the hook prints nothing", async () => {
  const home = homeNamed("silent");
  mkdirSync(dirname(socketIn(home)), { recursive: true });
  const silent = Bun.serve({ unix: socketIn(home), fetch: () => new Promise<Response>(() => {}) });
  stops.push(() => void silent.stop(true));

  const start = performance.now();
  const hookRun = await run(hookOf("post_agent"), payload("post_agent", "first"), { HOME: home });
  const elapsed = performance.now() - start;

  expect(hookRun).toEqual(quiet);
  expect(elapsed).toBeGreaterThan(900);
  expect(elapsed).toBeLessThan(10_000);
});
