import { afterAll, expect, test } from "bun:test";
import { chmodSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { terminalCapture, terminalHeaders } from "@blossom/adapter";
import type { HookEvent } from "../source/hook/event.ts";
import { listenForClaudeCodeHooks } from "../source/hook/server.ts";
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
  TERM_PROGRAM?: string;
  __CFBundleIdentifier?: string;
  TMUX_PANE?: string;
  CURL_HOME?: string;
  XDG_CONFIG_HOME?: string;
  CLAUDE_CODE_ENTRYPOINT?: string;
  SHELLOPTS?: string;
  PPID?: string;
  CLAUDE_PID?: string;
  GROK_HOOK_EVENT?: string;
  DEVIN_PROJECT_DIR?: string;
  TRAE_PROJECT_DIR?: string;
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
const processThatIsOnlyDigits =
  "{ case ${CLAUDE_PID-} in ''|*[!0-9]*|???????????*) process=${PPID-};; *) process=${CLAUDE_PID-};; esac; ";
const processOfClaudeCode = '--header "Blossom-Process: ${process-}"';
const forgedPayload = JSON.stringify({ session_id: "forged", hook_event_name: "SessionEnd" });
const bodyInTheProcess = `4821\r\nContent-Length: ${forgedPayload.length}\r\n\r\n${forgedPayload}`;
const processThatRunsTheHooks = String(process.pid);
const quiet: HookRun = { exitCode: 0, output: "" };
const longerThanAnyTest = 75_000;
const skippedInAHeadlessRun = '/bin/test "${CLAUDE_CODE_ENTRYPOINT-}" = sdk-cli || ';
const skippedInAnotherAgent =
  '/bin/test -n "${GROK_HOOK_EVENT-}${DEVIN_PROJECT_DIR-}${TRAE_PROJECT_DIR-}" || ';
const headless: Partial<Surroundings> = { CLAUDE_CODE_ENTRYPOINT: "sdk-cli" };
const entrypointsThatReport: Partial<Surroundings>[] = [{}, { CLAUDE_CODE_ENTRYPOINT: "cli" }];
const otherAgents: Partial<Surroundings>[] = [
  { GROK_HOOK_EVENT: "pre_tool_use" },
  { DEVIN_PROJECT_DIR: "/project" },
  { TRAE_PROJECT_DIR: "/project" },
];
const otherAgentsLeftEmpty: Partial<Surroundings> = {
  GROK_HOOK_EVENT: "",
  DEVIN_PROJECT_DIR: "",
  TRAE_PROJECT_DIR: "",
};
const shells = ["/bin/sh", "/bin/bash", "/bin/zsh"];
const variablesAnotherAgentChecksBeforeAHookRuns = /\$(?:\{([A-Za-z_]\w*)\}|([A-Za-z_]\w*))/gu;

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
  shellPath = "/bin/sh",
): Promise<HookRun> {
  const shell = Bun.spawn([shellPath, "-c", command], {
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

function socketIn(home: string): string {
  return join(home, "Library", "Application Support", "Blossom", "claude", "socket");
}

function listenIn(home: string, answer: string): Listener {
  const socketPath = socketIn(home);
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

test("every hook skips a headless run and another agent, then runs the curl of the system without the configuration of the user", () => {
  for (const { eventName, command } of commands) {
    const trap = eventName === "StopFailure" ? "trap '' TERM; " : "";
    const capture = eventName === "UserPromptSubmit" ? `${terminalCapture} ` : "";
    const start = `${trap}${skippedInAHeadlessRun}${skippedInAnotherAgent}${processThatIsOnlyDigits}${capture}/usr/bin/curl -q `;

    const bound =
      eventName === "PermissionRequest"
        ? " --silent --fail --max-time 60 "
        : " --silent --output /dev/null --max-time 1 ";

    expect(command.startsWith(start)).toBe(true);
    expect(command).toContain(bound);
    expect(command).toContain(` --unix-socket ${socketOfTheUser} ${processOfClaudeCode} `);
    expect(command.endsWith(" --json @- http://localhost/; } || /usr/bin/true")).toBe(true);
  }
});

test("the only variable a hook names without a default is HOME, so an agent that checks them runs it", () => {
  for (const { command } of commands) {
    const named = [...command.matchAll(variablesAnotherAgentChecksBeforeAHookRuns)].map(
      (match) => match[1] ?? match[2],
    );
    expect(named).toEqual(["HOME"]);
  }
});

test("only the hook of a prompt finds the terminal, with the capture of the sdk", () => {
  for (const { eventName, command } of commands) {
    const findsIt = eventName === "UserPromptSubmit";

    expect(command.includes(terminalCapture)).toBe(findsIt);
    expect(command.includes(` ${processOfClaudeCode} ${terminalHeaders} --json @- `)).toBe(findsIt);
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

test("every hook names the process claude code gives, or else the parent of its shell", async () => {
  const surroundings = hostileSurroundings("named");
  const listener = listenIn(surroundings.HOME, "");
  const namedIn: [Partial<Surroundings>, string][] = [
    [{ CLAUDE_PID: "4821" }, "4821"],
    [{ CLAUDE_PID: "4821", PPID: "4822" }, "4821"],
    [{}, processThatRunsTheHooks],
    [{ CLAUDE_PID: "" }, processThatRunsTheHooks],
    [{ PPID: "4822\r\nBlossom-Process: 4823" }, processThatRunsTheHooks],
    [{ CLAUDE_PID: "evil" }, processThatRunsTheHooks],
    [{ CLAUDE_PID: "4821\r\nBlossom-Process: 4822" }, processThatRunsTheHooks],
    [{ CLAUDE_PID: bodyInTheProcess }, processThatRunsTheHooks],
    [{ CLAUDE_PID: "48214821482" }, processThatRunsTheHooks],
  ];

  for (const [environment] of namedIn) {
    for (const command of commands) {
      expect(await run(command, { ...surroundings, ...environment })).toEqual(quiet);
    }
  }
  expect(listener.processes).toEqual(
    namedIn.flatMap(([, process]) => eventNames.map(() => process)),
  );
  expect(listener.received).toEqual(namedIn.flatMap(() => eventNames.map(payloadOf)));
  await listener.stop();
});

test("a hook run through a wrapper names the process claude code gives, and without one the wrapper", async () => {
  const surroundings = hostileSurroundings("wrapped");
  const listener = listenIn(surroundings.HOME, "");
  const wrapper = join(root, "wrapper");
  writeFileSync(wrapper, '#!/bin/sh\n/bin/sh -c "$1"\n');
  chmodSync(wrapper, 0o755);
  const wrappers: number[] = [];

  for (const environment of [{ CLAUDE_PID: processThatRunsTheHooks }, {}]) {
    for (const { eventName, command } of commands) {
      const wrapped = Bun.spawn([wrapper, command], {
        env: { ...surroundings, ...environment },
        stdin: new Blob([payloadOf(eventName)]),
        stdout: "pipe",
        stderr: "ignore",
      });
      wrappers.push(wrapped.pid);

      expect(await new Response(wrapped.stdout).text()).toBe("");
      expect(await wrapped.exited).toBe(0);
    }
  }
  expect(wrappers).not.toContain(process.pid);
  expect(listener.processes).toEqual([
    ...eventNames.map(() => processThatRunsTheHooks),
    ...wrappers.slice(eventNames.length).map(String),
  ]);
  await listener.stop();
});

test("the adapter keeps the process a hook names only when it is a process identifier", async () => {
  const surroundings = hostileSurroundings("kept");
  const kept: (number | undefined)[] = [];
  const keep = (event: HookEvent): void => {
    kept.push(event.processIdentifier);
  };
  const stopListening = await listenForClaudeCodeHooks(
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
  const namedAndKept: [Partial<Surroundings>, number | undefined][] = [
    [{ CLAUDE_PID: "4821" }, 4821],
    [{}, process.pid],
    [{ CLAUDE_PID: "evil" }, process.pid],
    [{ CLAUDE_PID: "0" }, undefined],
    [{ CLAUDE_PID: "-4821" }, process.pid],
    [{ CLAUDE_PID: "4821 4822" }, process.pid],
    [{ CLAUDE_PID: "4821\r\nBlossom-Process: 4822" }, process.pid],
    [{ CLAUDE_PID: bodyInTheProcess }, process.pid],
  ];

  for (const [environment] of namedAndKept) {
    for (const command of commands) {
      expect(await run(command, { ...surroundings, ...environment })).toEqual(quiet);
    }
  }
  while (kept.length < namedAndKept.length * commands.length) {
    await Bun.sleep(1);
  }
  expect(kept).toEqual(namedAndKept.flatMap(([, process]) => commands.map(() => process)));
  stopListening();
});

test("the adapter reads the terminal the hook of a prompt found, and no other hook finds one", async () => {
  const surroundings = hostileSurroundings("terminal");
  const found: HookEvent[] = [];
  const stopListening = await listenForClaudeCodeHooks(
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

  for (const shellPath of shells) {
    for (const command of commands) {
      expect(await run(command, { ...surroundings, ...terminal }, shellPath)).toEqual(quiet);
    }
  }
  while (found.length < shells.length * commands.length) {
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

test("a hook run by another agent posts nothing and prints nothing in sh, bash and zsh, with a listener on the socket", async () => {
  const surroundings = hostileSurroundings("other");
  const listener = listenIn(surroundings.HOME, allowance);

  for (const shellPath of shells) {
    for (const agent of otherAgents) {
      for (const entrypoint of entrypointsThatReport) {
        for (const command of commands) {
          expect(
            await run(command, { ...surroundings, ...entrypoint, ...agent }, shellPath),
          ).toEqual(quiet);
        }
      }
    }
  }
  expect(listener.received).toEqual([]);
  await listener.stop();
});

test("a hook run by another agent does not fail in a shell that refuses a variable that is not set", async () => {
  const strict = { HOME: join(root, "strict"), SHELLOPTS: "nounset" };

  for (const agent of otherAgents) {
    for (const command of commands) {
      expect(await run(command, { ...strict, ...agent })).toEqual(quiet);
    }
  }
});

test("variables of another agent left empty do not skip a session of claude code in sh, bash and zsh", async () => {
  const answer = allowance.replace("allow", "deny");
  const surroundings = hostileSurroundings("empty");
  const listener = listenIn(surroundings.HOME, answer);

  for (const shellPath of shells) {
    for (const command of commands) {
      expect(await run(command, { ...surroundings, ...otherAgentsLeftEmpty }, shellPath)).toEqual({
        exitCode: 0,
        output: isAnObservation(command) ? "" : answer,
      });
    }
  }
  expect(listener.received).toEqual(shells.flatMap(() => eventNames.map(payloadOf)));
  await listener.stop();
});
