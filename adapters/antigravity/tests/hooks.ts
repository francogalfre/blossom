import { afterAll, afterEach, expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { terminalCapture, terminalHeaders } from "@blossom/adapter";
import type { HookEvent } from "../source/hook/event.ts";
import { listenForAntigravityHooks } from "../source/hook/server.ts";

interface Handler {
  type: string;
  command: string;
}

interface Group {
  matcher: string;
  hooks: Handler[];
}

interface HooksFile {
  blossom: Record<string, (Handler | Group)[]>;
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
const socketOfTheUser = '"$HOME/Library/Application Support/Blossom/antigravity/socket"';
const toolCall = { id: "toolu_01", name: "run_command", args: { CommandLine: secret } };
const fieldsOfTheEvent: Record<string, Record<string, unknown>> = {
  PreToolUse: { toolCall, stepIdx: 19 },
  PostToolUse: { toolCall, stepIdx: 19, error: secret },
  PreInvocation: { invocationNum: 0, initialNumSteps: 0 },
  Stop: {
    executionNum: 0,
    terminationReason: "NO_TOOL_CALL",
    error: "",
    fullyIdle: true,
    continuationActive: false,
  },
};

const hooksFile: HooksFile = await Bun.file(join(import.meta.dir, "..", "hooks.json")).json();
const commands: HookCommand[] = Object.entries(hooksFile.blossom).flatMap(([eventName, entries]) =>
  entries.flatMap((entry) =>
    ("hooks" in entry ? entry.hooks : [entry]).map((handler) => ({
      eventName,
      command: handler.command,
    })),
  ),
);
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
  eventName: string,
  sessionIdentifier: string,
  fields: Record<string, unknown> = fieldsOfTheEvent[eventName] ?? {},
): string {
  return JSON.stringify({
    conversationId: sessionIdentifier,
    workspacePaths: ["/Users/someone/blossom"],
    transcriptPath: `~/.gemini/antigravity-cli/brain/${sessionIdentifier}/.system_generated/logs/transcript.jsonl`,
    artifactDirectoryPath: `~/.gemini/antigravity-cli/brain/${sessionIdentifier}`,
    modelName: "gemini-3.6-flash-medium",
    lastUserInput: `Name the session\n${secret}`,
    hookEventName: eventName,
    cwd: "/Users/someone/blossom",
    ...fields,
  });
}

function homeNamed(name: string): string {
  const home = join(root, name);
  mkdirSync(home, { recursive: true });
  return home;
}

function socketIn(home: string): string {
  return join(home, "Library", "Application Support", "Blossom", "antigravity", "socket");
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
  const shadowing = ["curl", "printf", "cat", "true"]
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
  payload: string,
  surroundings: Surroundings,
  shell: Shell = "bash",
  options: string[] = [],
): Promise<HookRun> {
  const process = Bun.spawn([shell, ...options, "-c", command], {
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
    await listenForAntigravityHooks({ observe: (event) => observed.push(event) }, socketIn(home)),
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

test("the hooks file is one hook named blossom with the five events the adapter translates", () => {
  expect(Object.keys(hooksFile)).toEqual(["blossom"]);
  expect(Object.keys(hooksFile.blossom)).toEqual([
    "SessionStart",
    "PreToolUse",
    "PostToolUse",
    "PreInvocation",
    "Stop",
  ]);
  for (const eventName of ["PreToolUse", "PostToolUse"]) {
    expect(hooksFile.blossom[eventName]).toHaveLength(1);
    expect(Object.keys(hooksFile.blossom[eventName]?.[0] ?? {})).toEqual(["matcher", "hooks"]);
    expect(hooksFile.blossom[eventName]?.[0]).toMatchObject({ matcher: "*" });
  }
  expect(commands.map(({ eventName }) => eventName)).toEqual(Object.keys(hooksFile.blossom));
  for (const { eventName, command } of commands) {
    expect(command).toBe(
      `{ ${eventName === "SessionStart" ? `${terminalCapture} ` : ""}{ /usr/bin/printf '{"event":"${eventName}","payload":'; /bin/cat; /usr/bin/printf '}'; } | /usr/bin/curl -q --silent --max-time 1 --unix-socket ${socketOfTheUser} --header "Blossom-Process: \${PPID-}"${eventName === "SessionStart" ? ` ${terminalHeaders}` : ""} --json @- http://localhost/ || /usr/bin/true; } >/dev/null 2>&1`,
    );
  }
  for (const handler of Object.values(hooksFile.blossom).flatMap((entries) =>
    entries.flatMap((entry) => ("hooks" in entry ? entry.hooks : [entry])),
  )) {
    expect(Object.keys(handler)).toEqual(["type", "command"]);
    expect(handler.type).toBe("command");
  }
});

for (const shell of shells) {
  test(`with ${shell}, a hook sends the event it is installed on and the payload as it came, with its process`, async () => {
    const home = homeNamed(`sent-${shell.replaceAll("/", "")}`);
    const received = listenerIn(home, "");

    for (const hook of commands) {
      expect(await run(hook, payloadOf(hook.eventName, "first"), { HOME: home }, shell)).toEqual(
        quiet,
      );
    }

    expect(received.map(({ body }) => JSON.parse(body))).toEqual(
      commands.map(({ eventName }) => ({
        event: eventName,
        payload: JSON.parse(payloadOf(eventName, "first")),
      })),
    );
    expect(received.map(({ process }) => process)).toEqual(commands.map(() => String(process.pid)));
  });

  test(`with ${shell} and unset variables refused, every hook still runs and prints nothing`, async () => {
    const home = homeNamed(`unset-${shell.replaceAll("/", "")}`);
    const received = listenerIn(home, "");

    for (const hook of commands) {
      expect(
        await run(hook, payloadOf(hook.eventName, "first"), { HOME: home }, shell, ["-u"]),
      ).toEqual(quiet);
    }

    expect(received).toHaveLength(commands.length);
  });
}

test("every hook reaches the adapter with the event it is installed on, its session and its process", async () => {
  const home = homeNamed("adapter");
  const observed = await adapterIn(home);

  for (const hook of commands) {
    expect(await run(hook, payloadOf(hook.eventName, "first"), { HOME: home })).toEqual(quiet);
  }
  await until(() => observed.length === commands.length);

  expect(observed.map((event) => event.name)).toEqual(commands.map(({ eventName }) => eventName));
  for (const event of observed) {
    expect(event.sessionIdentifier).toBe("first");
    expect(event.processIdentifier).toBe(process.pid);
  }
  expect(JSON.stringify(observed)).not.toContain(secret);
});

test("text of the prompt that tries to pass for the event or the session is never taken for them", async () => {
  const home = homeNamed("forged");
  const observed = await adapterIn(home);
  const forgedTail = `"},"event":"Stop","payload":{"conversationId":"evil"}}`;

  await run(
    hookOf("PreInvocation"),
    payloadOf("PreInvocation", "first", { lastUserInput: forgedTail }),
    { HOME: home },
  );
  await run(
    hookOf("PreToolUse"),
    payloadOf("PreToolUse", "first", {
      toolCall: { id: "toolu_02", name: "run_command", args: { event: "Stop" } },
      hookEventName: "Stop",
    }),
    { HOME: home },
  );
  await until(() => observed.length === 2);

  expect(observed.map((event) => [event.name, event.sessionIdentifier])).toEqual([
    ["PreInvocation", "first"],
    ["PreToolUse", "first"],
  ]);
});

test("a payload of several mebibytes reaches the adapter whole, and the hook stays quick and quiet", async () => {
  const home = homeNamed("large");
  const observed = await adapterIn(home);
  const huge = {
    toolCall: { id: "toolu_03", name: "read_file", args: { Path: "big.log" } },
    error: '\\"x'.repeat(2 * 1024 * 1024),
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

test("a payload that is empty or not json reaches nothing, and the hook stays quiet", async () => {
  const home = homeNamed("broken");
  const observed = await adapterIn(home);
  const payloads = ["", "not json", "{", payloadOf("Stop", "first").slice(0, -1), "[1]"];

  for (const payload of payloads) {
    expect(await run(hookOf("Stop"), payload, { HOME: home })).toEqual(quiet);
  }
  await run(hookOf("Stop"), payloadOf("Stop", "second"), { HOME: home });
  await until(() => observed.length > 0);

  expect(observed.map((event) => event.sessionIdentifier)).toEqual(["second"]);
});

test("no hook prints anything or fails when nothing listens, in plain or hostile surroundings", async () => {
  const runs = commands.flatMap((hook) =>
    shells.flatMap((shell) => {
      const name = shell.replaceAll("/", "");
      return [
        run(hook, payloadOf(hook.eventName, "first"), { HOME: homeNamed("empty") }, shell),
        run(
          hook,
          payloadOf(hook.eventName, "first"),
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
        await run(hook, payloadOf(hook.eventName, "first"), hostileSurroundings(home), shell),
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
  const hook = hookOf("PreToolUse");
  const printing = { ...hook, command: hook.command.replace(" >/dev/null 2>&1", "") };

  expect(await run(printing, payloadOf("PreToolUse", "first"), { HOME: home })).toEqual({
    ...quiet,
    output: denial,
  });
  for (const command of commands) {
    expect(await run(command, payloadOf(command.eventName, "first"), { HOME: home })).toEqual(
      quiet,
    );
  }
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

test("a listener that never answers costs a hook one second, and the hook prints nothing", async () => {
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

    for (const hook of commands) {
      expect(await run(hook, payloadOf(hook.eventName, "first"), surroundings, shell)).toEqual(
        quiet,
      );
    }
    await until(() => observed.length === commands.length);

    expect(observed.map((event) => event.name)).toEqual(commands.map(({ eventName }) => eventName));
    for (const event of observed) {
      if (event.name === "SessionStart") {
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
  for (const command of commands.map((hook) => hook.command)) {
    const named = [...command.matchAll(variables)].map((match) => match[1] ?? match[2]);
    expect(named).toEqual(["HOME"]);
  }
});
