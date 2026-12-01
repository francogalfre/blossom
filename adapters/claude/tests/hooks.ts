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
}

interface HookRun {
  exitCode: number;
  output: string;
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

const settings: HookSettings = await Bun.file(join(import.meta.dir, "..", "settings.json")).json();
const commands: HookCommand[] = Object.entries(settings.hooks).flatMap(([eventName, groups]) =>
  groups.flatMap((group) => group.hooks.map(({ command }) => ({ eventName, command }))),
);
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
    stdin: new Blob([JSON.stringify(hook("first", eventName))]),
    stdout: "pipe",
    stderr: "ignore",
  });
  const output = await new Response(shell.stdout).text();
  return { exitCode: await shell.exited, output };
}

function isAnObservation({ eventName }: HookCommand): boolean {
  return eventName !== "PermissionRequest";
}

test("every event the adapter translates has one hook", () => {
  expect(commands.map(({ eventName }) => eventName)).toEqual([
    "SessionStart",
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

test("every hook runs the curl of the system, without the configuration of the user", () => {
  for (const { eventName, command } of commands) {
    const start =
      eventName === "StopFailure" ? "trap '' TERM; /usr/bin/curl -q " : "/usr/bin/curl -q ";

    const bound =
      eventName === "PermissionRequest"
        ? " --silent --fail --max-time 60 "
        : " --silent --output /dev/null --max-time 1 ";

    expect(command.startsWith(start)).toBe(true);
    expect(command).toContain(bound);
    expect(command).toContain(` --unix-socket ${socketOfTheUser} `);
    expect(command.endsWith(" || /usr/bin/true")).toBe(true);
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
      commands.map((command) => run(command, surroundings)),
    ),
  );

  expect(runs.length).toBe(130);
  for (const hookRun of await Promise.all(runs)) {
    expect(hookRun).toEqual({ exitCode: 0, output: "" });
  }
});

test("only the hook of a permission prints the response, and nothing else", async () => {
  const answer = allowance.replace("allow", "deny");
  const surroundings = surroundingsWith("answered", configurationThatAllows).at(-1);
  if (surroundings === undefined) {
    throw new Error("there are no surroundings");
  }
  const socketPath = join(
    surroundings.HOME,
    "Library",
    "Application Support",
    "Blossom",
    "claude",
    "socket",
  );
  mkdirSync(dirname(socketPath), { recursive: true });
  const server = Bun.serve({ unix: socketPath, fetch: () => new Response(answer) });

  for (const command of commands) {
    expect(await run(command, surroundings)).toEqual({
      exitCode: 0,
      output: isAnObservation(command) ? "" : answer,
    });
  }
  await server.stop(true);
});
