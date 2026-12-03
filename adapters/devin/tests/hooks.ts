import { afterAll, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { type HookEvent, listenForHookEvents, terminalCapture } from "@blossom/adapter";
import { dialectOfDevin } from "../source/dialect.ts";

interface HookSettings {
  hooks: Record<string, { hooks: { command: string }[] }[]>;
}

interface HookCommand {
  eventName: string;
  command: string;
}

interface HookRun {
  exitCode: number;
  output: string;
}

const approval = JSON.stringify({ decision: "approve" });
const quiet: HookRun = { exitCode: 0, output: "" };
const shells = ["/bin/sh", "/bin/bash", "/bin/zsh"];
const variablesAShellExpands = /\$(?:\{([A-Za-z_]\w*)\}|([A-Za-z_]\w*))/gu;
const project = "/Users/someone/My Project";

async function commandsOf(path: string): Promise<HookCommand[]> {
  const settings: HookSettings = await Bun.file(path).json();
  return Object.entries(settings.hooks).flatMap(([eventName, groups]) =>
    groups.flatMap((group) => group.hooks.map(({ command }) => ({ eventName, command }))),
  );
}

const commands = await commandsOf(join(import.meta.dir, "..", "config.json"));
const commandsOfClaudeCode = await commandsOf(
  join(import.meta.dir, "..", "..", "claude", "settings.json"),
);
const eventNames = commands.map(({ eventName }) => eventName);
const root = mkdtempSync("/tmp/blossom");

afterAll(() => {
  rmSync(root, { recursive: true });
});

function payloadOf(eventName: string): string {
  return JSON.stringify({
    hook_event_name: eventName,
    session_id: "3f8d1c2a",
    prompt_id: "b71e9d40",
  });
}

function homeWithACurlConfiguration(name: string): string {
  const home = join(root, name);
  mkdirSync(home, { recursive: true });
  writeFileSync(join(home, ".curlrc"), `write-out = ${approval}\n`);
  return home;
}

function socketIn(home: string, name = "devin"): string {
  return join(home, "Library", "Application Support", "Blossom", name, "socket");
}

async function run(
  { eventName, command }: HookCommand,
  environment: Record<string, string>,
  shellPath = "/bin/bash",
): Promise<HookRun> {
  const shell = Bun.spawn([shellPath, "-c", command], {
    env: environment,
    stdin: new Blob([payloadOf(eventName)]),
    stdout: "pipe",
    stderr: "ignore",
  });
  const output = await new Response(shell.stdout).text();
  return { exitCode: await shell.exited, output };
}

function listenedAt(socketPath: string, received: string[], answer: string): () => Promise<void> {
  mkdirSync(dirname(socketPath), { recursive: true });
  const server = Bun.serve({
    unix: socketPath,
    async fetch(request) {
      received.push(await request.text());
      return new Response(answer);
    },
  });
  return () => server.stop(true);
}

test("every event the adapter reads has one hook", () => {
  expect(eventNames).toEqual([
    "UserPromptSubmit",
    "PreToolUse",
    "PermissionRequest",
    "PostToolUse",
    "Stop",
    "SessionEnd",
  ]);
});

test("the only variable a hook names without a default is HOME", () => {
  for (const { command } of commands) {
    const named = [...command.matchAll(variablesAShellExpands)].map(
      (match) => match[1] ?? match[2],
    );
    expect(named).toEqual(["HOME"]);
  }
});

test("only the hook of a prompt finds the terminal", () => {
  for (const { eventName, command } of commands) {
    expect(command.includes(terminalCapture)).toBe(eventName === "UserPromptSubmit");
  }
});

test("no hook prints anything or fails with nothing listening, whatever curl is told, in sh, bash and zsh", async () => {
  const home = homeWithACurlConfiguration("closed");

  for (const shellPath of shells) {
    for (const command of commands) {
      for (const environment of [
        { HOME: home },
        { HOME: home, SHELLOPTS: "nounset" },
        { HOME: home, DEVIN_PROJECT_DIR: "/one\nBlossom-Process: 1", PPID: "2" },
      ]) {
        expect(await run(command, environment, shellPath)).toEqual(quiet);
      }
    }
  }
});

test("every hook posts its payload with its process and its folder, and only the permission request prints the answer", async () => {
  const home = homeWithACurlConfiguration("answered");
  const found: HookEvent[] = [];
  const received: string[] = [];
  const stop = listenedAt(socketIn(home), received, approval);

  for (const shellPath of shells) {
    received.length = 0;
    for (const command of commands) {
      expect(await run(command, { HOME: home, DEVIN_PROJECT_DIR: project }, shellPath)).toEqual({
        exitCode: 0,
        output: command.eventName === "PermissionRequest" ? approval : "",
      });
    }
    expect(received).toEqual(eventNames.map(payloadOf));
  }
  await stop();

  const stopListening = await listenForHookEvents(
    "devin",
    {
      observe: (event) => found.push(event),
      decide: (event) => {
        found.push(event);
        return Promise.resolve(undefined);
      },
    },
    socketIn(home),
    75_000,
    dialectOfDevin,
  );
  for (const command of commands) {
    await run(command, { HOME: home, DEVIN_PROJECT_DIR: project, TERM_PROGRAM: "Apple_Terminal" });
  }
  while (found.length < commands.length) {
    await Bun.sleep(1);
  }
  expect(found.map((event) => event.processIdentifier)).toEqual(commands.map(() => process.pid));
  expect(found.map((event) => event.workingDirectory)).toEqual(commands.map(() => project));
  expect(found.map((event) => event.terminal?.program)).toEqual(
    eventNames.map((eventName) =>
      eventName === "UserPromptSubmit" ? "Apple_Terminal" : undefined,
    ),
  );
  stopListening();
});

test("a session of devin runs the hooks of claude code too, and only those of devin post, so it is counted once", async () => {
  const home = homeWithACurlConfiguration("both");
  const receivedByClaudeCode: string[] = [];
  const receivedByDevin: string[] = [];
  const stopClaudeCode = listenedAt(socketIn(home, "claude"), receivedByClaudeCode, approval);
  const stopDevin = listenedAt(socketIn(home, "devin"), receivedByDevin, "");
  const environment = { HOME: home, DEVIN_PROJECT_DIR: project };

  for (const command of [...commandsOfClaudeCode, ...commands]) {
    expect(await run(command, environment)).toEqual(quiet);
  }

  expect(receivedByClaudeCode).toEqual([]);
  expect(receivedByDevin).toEqual(eventNames.map(payloadOf));
  await stopClaudeCode();
  await stopDevin();
});
