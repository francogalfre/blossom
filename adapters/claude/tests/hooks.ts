import { afterAll, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { hook } from "./payload.ts";

interface HookSettings {
  hooks: Record<string, { hooks: { command: string }[] }[]>;
}

interface HookCommand {
  eventName: string;
  command: string;
}

interface Surroundings {
  HOME: string;
  CURL_HOME?: string;
  XDG_CONFIG_HOME?: string;
  CLAUDE_CODE_ENTRYPOINT?: string;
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
const socketOfTheUser = '"$HOME/Library/Application Support/Blossom/claude/socket"';
const processOfClaudeCode = '--header "Blossom-Process: $PPID"';
const processThatRunsTheHooks = String(process.pid);
const skippedInAHeadlessRun = '/bin/test "${CLAUDE_CODE_ENTRYPOINT-}" = sdk-cli || ';
const headless: Partial<Surroundings> = { CLAUDE_CODE_ENTRYPOINT: "sdk-cli" };
const entrypointsThatReport: Partial<Surroundings>[] = [{}, { CLAUDE_CODE_ENTRYPOINT: "cli" }];

const settings: HookSettings = await Bun.file(join(import.meta.dir, "..", "settings.json")).json();
const commands: HookCommand[] = Object.entries(settings.hooks).flatMap(([eventName, groups]) =>
  groups.flatMap((group) => group.hooks.map(({ command }) => ({ eventName, command }))),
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

async function run(
  { eventName, command }: HookCommand,
  surroundings: Surroundings,
): Promise<HookRun> {
  const shell = Bun.spawn(["/bin/sh", "-c", command], {
    env: { ...surroundings },
    stdin: new Blob([payloadOf(eventName)]),
    stdout: "pipe",
    stderr: "ignore",
  });
  const output = await new Response(shell.stdout).text();
  return { exitCode: await shell.exited, output };
}

function payloadOf(eventName: string): string {
  return JSON.stringify(hook("first", eventName));
}

function isAnObservation({ eventName }: HookCommand): boolean {
  return eventName !== "PermissionRequest";
}

function hostileSurroundings(name: string): Surroundings {
  const surroundings = surroundingsWith(name, configurationThatAllows).at(-1);
  if (surroundings === undefined) {
    throw new Error("there are no surroundings");
  }
  return surroundings;
}

function listenIn(home: string, answer: string): Listener {
  const socketPath = join(home, "Library", "Application Support", "Blossom", "claude", "socket");
  mkdirSync(dirname(socketPath), { recursive: true });
  const received: string[] = [];
  const processes: (string | null)[] = [];
  const server = Bun.serve({
    unix: socketPath,
    async fetch(request) {
      received.push(await request.text());
      processes.push(request.headers.get("Blossom-Process"));
      return new Response(answer);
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
    "PostToolUseFailure",
    "PostToolBatch",
    "Notification",
    "SubagentStart",
    "SubagentStop",
    "Stop",
    "StopFailure",
    "SessionEnd",
  ]);
});

test("every hook skips a headless run, then runs the curl of the system without the configuration of the user", () => {
  for (const { eventName, command } of commands) {
    const trap = eventName === "StopFailure" ? "trap '' TERM; " : "";
    const start = `${trap}${skippedInAHeadlessRun}/usr/bin/curl -q `;

    const bound =
      eventName === "PermissionRequest"
        ? " --silent --fail --max-time 60 "
        : " --silent --output /dev/null --max-time 1 ";

    expect(command.startsWith(start)).toBe(true);
    expect(command).toContain(bound);
    expect(command).toContain(` --unix-socket ${socketOfTheUser} ${processOfClaudeCode} `);
    expect(command.endsWith(" --json @- http://localhost/ || /usr/bin/true")).toBe(true);
  }
});

test("a curl that reads the configuration prints what it says, with nothing listening", async () => {
  const observation = commands.find(isAnObservation);
  if (observation === undefined) {
    throw new Error("there is no hook of an observation");
  }
  const obedient = { ...observation, command: observation.command.replace(" -q ", " ") };

  for (const surroundings of surroundingsWith("obeyed", configurationThatAllows)) {
    expect(await run(obedient, surroundings)).toEqual({ exitCode: 0, output: allowance });
  }
});

test("no hook prints anything when nothing listens, whatever the configuration of the user says", async () => {
  const runs = configurationsThatAllow.flatMap((configuration, position) =>
    surroundingsWith(`closed${position}`, configuration).flatMap((surroundings) =>
      [...entrypointsThatReport, headless].flatMap((entrypoint) =>
        commands.map((command) => run(command, { ...surroundings, ...entrypoint })),
      ),
    ),
  );

  expect(runs.length).toBe(360);
  for (const hookRun of await Promise.all(runs)) {
    expect(hookRun).toEqual({ exitCode: 0, output: "" });
  }
});

test("no hook fails in a shell that refuses a variable that is not set", async () => {
  const strict = { HOME: join(root, "strict"), SHELLOPTS: "nounset" };

  for (const command of commands) {
    expect(await run(command, strict)).toEqual({ exitCode: 0, output: "" });
  }
});

test("a session that is not headless posts every hook, and only that of a permission prints the response", async () => {
  const answer = allowance.replace("allow", "deny");
  const surroundings = hostileSurroundings("answered");
  const listener = listenIn(surroundings.HOME, answer);

  for (const entrypoint of entrypointsThatReport) {
    for (const command of commands) {
      expect(await run(command, { ...surroundings, ...entrypoint })).toEqual({
        exitCode: 0,
        output: isAnObservation(command) ? "" : answer,
      });
    }
  }
  expect(listener.received).toEqual([...eventNames, ...eventNames].map(payloadOf));
  expect(listener.processes).toEqual(listener.received.map(() => processThatRunsTheHooks));
  await listener.stop();
});

test("every hook names the parent of its shell, whatever the environment calls it", async () => {
  const surroundings = hostileSurroundings("named");
  const listener = listenIn(surroundings.HOME, "");

  for (const command of commands) {
    await run(command, { ...surroundings, PPID: "1\r\nBlossom-Process: 1" });
  }
  expect(listener.processes).toEqual(eventNames.map(() => processThatRunsTheHooks));
  await listener.stop();
});

test("a headless run posts no hook and prints nothing, with a listener on the socket", async () => {
  const surroundings = hostileSurroundings("headless");
  const listener = listenIn(surroundings.HOME, allowance);

  for (const command of commands) {
    expect(await run(command, { ...surroundings, ...headless })).toEqual({
      exitCode: 0,
      output: "",
    });
  }
  expect(listener.received).toEqual([]);
  await listener.stop();
});
