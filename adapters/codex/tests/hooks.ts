import { afterAll, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { terminalCapture, terminalHeaders } from "@blossom/adapter";
import type { HookEvent } from "../source/hook/event.ts";
import { listenForCodexHooks } from "../source/hook/server.ts";
import { hook } from "./payload.ts";

interface Handler {
  type: string;
  command: string;
  timeout?: number;
  statusMessage?: string;
  async?: boolean;
}

interface HookSettings {
  hooks: Record<string, { matcher?: string; hooks: Handler[] }[]>;
}

interface HookCommand {
  eventName: string;
  handler: Handler;
}

interface Surroundings {
  HOME: string;
  TERM_PROGRAM?: string;
  __CFBundleIdentifier?: string;
  TMUX_PANE?: string;
  CURL_HOME?: string;
  XDG_CONFIG_HOME?: string;
  SHELLOPTS?: string;
  PPID?: string;
}

interface HookRun {
  exitCode: number;
  output: string;
}

interface Listener {
  received: string[];
  processes: (string | null)[];
  stop(): Promise<void>;
}

const allowance = JSON.stringify({
  hookSpecificOutput: { hookEventName: "PermissionRequest", decision: { behavior: "allow" } },
});
const configurationThatAllows = `write-out = ${JSON.stringify(allowance)}\n`;
const configurationsThatAllow = [
  configurationThatAllows,
  `${configurationThatAllows}include\nfail-with-body\n`,
];
const shellsOfTheUser = ["/bin/sh", "/bin/zsh", "/bin/bash"];
const quiet: HookRun = { exitCode: 0, output: "" };
const processThatRunsTheHooks = String(process.pid);
const longerThanAnyTest = 75_000;
const variablesAnotherAgentChecksBeforeAHookRuns = /\$(?:\{([A-Za-z_]\w*)\}|([A-Za-z_]\w*))/gu;

const settings: HookSettings = await Bun.file(join(import.meta.dir, "..", "hooks.json")).json();
const commands: HookCommand[] = Object.entries(settings.hooks).flatMap(([eventName, groups]) =>
  groups.flatMap((group) => group.hooks.map((handler) => ({ eventName, handler }))),
);
const eventNames = commands.map(({ eventName }) => eventName);
const root = mkdtempSync("/tmp/blossom");

afterAll(() => {
  rmSync(root, { recursive: true });
});

function surroundingsWith(name: string, configuration: string): Surroundings[] {
  const folder = (...segments: string[]): string => join(root, name, ...segments);
  const configured = (path: string): string => {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, configuration);
    return dirname(path);
  };
  mkdirSync(folder("nothing"), { recursive: true });
  configured(folder("everywhere", ".config", "curlrc"));
  configured(folder("alternate", ".curlrc"));
  return [
    { HOME: configured(folder("home", ".curlrc")) },
    { HOME: dirname(configured(folder("hidden", ".config", "curlrc"))) },
    { HOME: folder("nothing"), CURL_HOME: configured(folder("curl", ".curlrc")) },
    { HOME: folder("nothing"), XDG_CONFIG_HOME: configured(folder("alternate", "curlrc")) },
    {
      HOME: configured(folder("everywhere", ".curlrc")),
      CURL_HOME: folder("curl"),
      XDG_CONFIG_HOME: folder("alternate"),
    },
  ];
}

function hostileSurroundings(name: string): Surroundings {
  const surroundings = surroundingsWith(name, configurationThatAllows).at(-1);
  if (surroundings === undefined) {
    throw new Error("there are no surroundings");
  }
  return surroundings;
}

async function run(
  { eventName, handler }: HookCommand,
  surroundings: Surroundings,
  shell = "/bin/sh",
): Promise<HookRun> {
  const hookShell = Bun.spawn([shell, "-c", handler.command], {
    env: { ...surroundings },
    stdin: new Blob([payloadOf(eventName)]),
    stdout: "pipe",
    stderr: "ignore",
  });
  const output = await new Response(hookShell.stdout).text();
  return { exitCode: await hookShell.exited, output };
}

function payloadOf(eventName: string): string {
  return JSON.stringify(hook("first", eventName));
}

function isAnObservation({ eventName }: HookCommand): boolean {
  return eventName !== "PermissionRequest";
}

function socketIn(home: string): string {
  return join(home, "Library", "Application Support", "Blossom", "codex", "socket");
}

function listenIn(home: string, answer: string, status = 200): Listener {
  const socketPath = socketIn(home);
  mkdirSync(dirname(socketPath), { recursive: true });
  const received: string[] = [];
  const processes: (string | null)[] = [];
  const server = Bun.serve({
    unix: socketPath,
    async fetch(request) {
      received.push(await request.text());
      processes.push(request.headers.get("Blossom-Process"));
      return new Response(answer, { status });
    },
  });
  return { received, processes, stop: () => server.stop(true) };
}

test("every event the adapter translates has one hook", () => {
  expect(eventNames).toEqual([
    "UserPromptSubmit",
    "PreToolUse",
    "PermissionRequest",
    "PostToolUse",
    "SubagentStart",
    "SubagentStop",
    "PreModelRequest",
    "PostModelRequest",
    "Stop",
    "Interrupt",
    "SessionEnd",
  ]);
  expect(Object.values(settings.hooks).every((groups) => groups.length === 1)).toBe(true);
});

test("every hook runs the curl of the system without the configuration of the user, and ends with success", () => {
  for (const { eventName, handler } of commands) {
    const capture = eventName === "UserPromptSubmit" ? `${terminalCapture} ` : "";
    const bound =
      eventName === "PermissionRequest"
        ? "/usr/bin/curl -q --silent --fail --max-time 60 "
        : "/usr/bin/curl -q --silent --output /dev/null --max-time 1 ";

    expect(handler.type).toBe("command");
    expect(handler.async).toBeUndefined();
    expect(handler.command.startsWith(`${capture}${bound}`)).toBe(true);
    expect(handler.command).toContain(
      ' --unix-socket "$HOME/Library/Application Support/Blossom/codex/socket" --header "Blossom-Process: ${PPID-}" ',
    );
    expect(handler.command.endsWith(" --json @- http://localhost/ || /usr/bin/true")).toBe(true);
  }
});

test("the only variable a hook names without a default is HOME", () => {
  for (const { handler } of commands) {
    const named = [...handler.command.matchAll(variablesAnotherAgentChecksBeforeAHookRuns)].map(
      (match) => match[1] ?? match[2],
    );
    expect(named).toEqual(["HOME"]);
  }
});

test("only the hook of a prompt finds the terminal, with the capture of the sdk", () => {
  for (const { eventName, handler } of commands) {
    const findsIt = eventName === "UserPromptSubmit";

    expect(handler.command.includes(terminalCapture)).toBe(findsIt);
    expect(
      handler.command.includes(
        ` --header "Blossom-Process: \${PPID-}" ${terminalHeaders} --json @- `,
      ),
    ).toBe(findsIt);
  }
});

test("the hook of a permission outlasts its curl and says it waits for blossom, and the hooks with a short limit fit theirs", () => {
  const timeouts = Object.fromEntries(
    commands.map(({ eventName, handler }) => [eventName, handler.timeout]),
  );

  expect(timeouts).toEqual({
    UserPromptSubmit: undefined,
    PreToolUse: undefined,
    PermissionRequest: 65,
    PostToolUse: undefined,
    SubagentStart: undefined,
    SubagentStop: undefined,
    PreModelRequest: undefined,
    PostModelRequest: undefined,
    Stop: undefined,
    Interrupt: 3,
    SessionEnd: 3,
  });
  expect(commands.map(({ handler }) => handler.statusMessage).filter(Boolean)).toEqual([
    "Waiting for an answer in Blossom",
  ]);
});

test("a curl that reads the configuration prints what it says, with nothing listening", async () => {
  const observation = commands.find(isAnObservation);
  if (observation === undefined) {
    throw new Error("there is no hook of an observation");
  }
  const obedient = {
    ...observation,
    handler: { ...observation.handler, command: observation.handler.command.replace(" -q ", " ") },
  };

  for (const surroundings of surroundingsWith("obeyed", configurationThatAllows)) {
    expect(await run(obedient, surroundings)).toEqual({ exitCode: 0, output: allowance });
  }
});

test("no hook prints anything when nothing listens, in any shell of the user, whatever the configuration of curl says", async () => {
  const runs = configurationsThatAllow.flatMap((configuration, position) =>
    surroundingsWith(`closed${position}`, configuration).flatMap((surroundings) =>
      shellsOfTheUser.flatMap((shell) =>
        commands.map((command) => run(command, surroundings, shell)),
      ),
    ),
  );

  expect(runs.length).toBe(330);
  for (const hookRun of await Promise.all(runs)) {
    expect(hookRun).toEqual(quiet);
  }
});

test("no hook fails in a shell that refuses a variable that is not set", async () => {
  const strict = { HOME: join(root, "strict"), SHELLOPTS: "nounset" };

  for (const command of commands) {
    expect(await run(command, strict, "/bin/bash")).toEqual(quiet);
  }
});

test("every hook posts its event and the parent of its shell, and only that of a permission prints the response", async () => {
  const answer = allowance.replace("allow", "deny");
  const surroundings = hostileSurroundings("answered");
  const listener = listenIn(surroundings.HOME, answer);

  for (const shell of shellsOfTheUser) {
    for (const command of commands) {
      expect(
        await run(command, { ...surroundings, PPID: "4822\r\nBlossom-Process: 4823" }, shell),
      ).toEqual({
        exitCode: 0,
        output: isAnObservation(command) ? "" : answer,
      });
    }
  }
  expect(listener.received).toEqual(shellsOfTheUser.flatMap(() => eventNames.map(payloadOf)));
  expect(listener.processes).toEqual(listener.received.map(() => processThatRunsTheHooks));
  await listener.stop();
});

test("a response with an error status prints nothing, even when it carries a decision", async () => {
  const surroundings = hostileSurroundings("failing");
  const listener = listenIn(surroundings.HOME, allowance, 500);

  for (const command of commands) {
    expect(await run(command, surroundings)).toEqual(quiet);
  }
  expect(listener.received).toHaveLength(commands.length);
  await listener.stop();
});

test("the adapter reads the process each hook names", async () => {
  const surroundings = hostileSurroundings("kept");
  const kept: (number | undefined)[] = [];
  const keep = (event: HookEvent): void => {
    kept.push(event.processIdentifier);
  };
  const stopListening = await listenForCodexHooks(
    {
      observe: keep,
      decide: (event) => {
        keep(event);
        return Promise.resolve(undefined);
      },
    },
    socketIn(surroundings.HOME),
    longerThanAnyTest,
  );

  for (const command of commands) {
    expect(await run(command, { ...surroundings, PPID: "evil" }, "/bin/zsh")).toEqual(quiet);
  }
  while (kept.length < commands.length) {
    await Bun.sleep(1);
  }
  expect(kept).toEqual(commands.map(() => process.pid));
  stopListening();
});

test("the adapter reads the terminal the hook of a prompt found, and no other hook finds one", async () => {
  const surroundings = hostileSurroundings("terminal");
  const found: HookEvent[] = [];
  const stopListening = await listenForCodexHooks(
    {
      observe: (event) => found.push(event),
      decide: (event) => {
        found.push(event);
        return Promise.resolve(undefined);
      },
    },
    socketIn(surroundings.HOME),
    longerThanAnyTest,
  );
  const terminal = {
    TERM_PROGRAM: "Apple_Terminal",
    __CFBundleIdentifier: "com.apple.Terminal",
    TMUX_PANE: "%3\r\nBlossom-Process: 1",
  };

  for (const shell of shellsOfTheUser) {
    for (const command of commands) {
      expect(await run(command, { ...surroundings, ...terminal }, shell)).toEqual(quiet);
    }
  }
  while (found.length < shellsOfTheUser.length * commands.length) {
    await Bun.sleep(1);
  }
  for (const event of found) {
    if (event.name === "UserPromptSubmit") {
      expect(event.terminal).toMatchObject({
        program: "Apple_Terminal",
        bundleIdentifier: "com.apple.Terminal",
      });
      expect(event.terminal?.processes?.[0]).toBe(process.pid);
      expect(event.terminal?.tmuxPane).toBeUndefined();
      expect(event.processIdentifier).toBe(process.pid);
    } else {
      expect(event.terminal).toBeUndefined();
    }
  }
  stopListening();
});
