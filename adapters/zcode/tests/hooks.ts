import { afterAll, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { type HookEvent, listenForHookEvents, terminalCapture } from "@blossom/adapter";

interface HookConfiguration {
  hooks: { events: Record<string, { hooks: { command: string }[] }[]> };
}

interface HookCommand {
  eventName: string;
  command: string;
}

interface HookRun {
  exitCode: number;
  output: string;
}

const allowance = JSON.stringify({
  hookSpecificOutput: { hookEventName: "PermissionRequest", decision: { behavior: "allow" } },
});
const quiet: HookRun = { exitCode: 0, output: "" };
const shells = ["/bin/sh", "/bin/bash", "/bin/zsh"];
const variablesAShellExpands = /\$(?:\{([A-Za-z_]\w*)\}|([A-Za-z_]\w*))/gu;
const configuration: HookConfiguration = await Bun.file(
  join(import.meta.dir, "..", "config.json"),
).json();
const commands: HookCommand[] = Object.entries(configuration.hooks.events).flatMap(
  ([eventName, groups]) =>
    groups.flatMap((group) => group.hooks.map(({ command }) => ({ eventName, command }))),
);
const eventNames = commands.map(({ eventName }) => eventName);
const root = mkdtempSync("/tmp/blossom");

afterAll(() => {
  rmSync(root, { recursive: true });
});

function payloadOf(eventName: string): string {
  return JSON.stringify({
    session_id: "session-123",
    transcript_path: "/tmp/zcode-hook/transcript.jsonl",
    cwd: "/workspace/demo",
    permission_mode: "default",
    hook_event_name: eventName,
  });
}

function homeWithACurlConfiguration(name: string): string {
  const home = join(root, name);
  mkdirSync(home, { recursive: true });
  writeFileSync(join(home, ".curlrc"), `write-out = ${JSON.stringify(allowance)}\n`);
  return home;
}

function socketIn(home: string): string {
  return join(home, "Library", "Application Support", "Blossom", "zcode", "socket");
}

async function run(
  { eventName, command }: HookCommand,
  environment: Record<string, string>,
  shellPath = "/bin/sh",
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

test("every event the adapter reads has one hook", () => {
  expect(eventNames).toEqual([
    "UserPromptSubmit",
    "PreToolUse",
    "PermissionRequest",
    "PostToolUse",
    "PostToolUseFailure",
    "Stop",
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
      expect(await run(command, { HOME: home }, shellPath)).toEqual(quiet);
      expect(await run(command, { HOME: home, SHELLOPTS: "nounset" }, shellPath)).toEqual(quiet);
      expect(await run(command, { HOME: home, PPID: "1\nBlossom-Process: 2" }, shellPath)).toEqual(
        quiet,
      );
    }
  }
});

test("every hook posts its payload with the process that runs it, and only the permission request prints the answer", async () => {
  const home = homeWithACurlConfiguration("answered");
  const answer = allowance.replace("allow", "deny");
  const found: HookEvent[] = [];
  const received: string[] = [];
  mkdirSync(dirname(socketIn(home)), { recursive: true });
  const server = Bun.serve({
    unix: socketIn(home),
    async fetch(request) {
      received.push(await request.text());
      return new Response(
        request.headers.get("Blossom-Process") === String(process.pid) ? answer : "",
      );
    },
  });

  for (const shellPath of shells) {
    received.length = 0;
    for (const command of commands) {
      expect(
        await run(
          command,
          { HOME: home, TERM_PROGRAM: "Apple_Terminal", ZCODE_SESSION_ID: "session-123" },
          shellPath,
        ),
      ).toEqual({
        exitCode: 0,
        output: command.eventName === "PermissionRequest" ? answer : "",
      });
    }
    expect(received).toEqual(eventNames.map(payloadOf));
  }
  await server.stop(true);

  const stopListening = await listenForHookEvents(
    "zcode",
    {
      observe: (event) => found.push(event),
      decide: (event) => {
        found.push(event);
        return Promise.resolve(undefined);
      },
    },
    socketIn(home),
    75_000,
  );
  for (const command of commands) {
    await run(command, { HOME: home, TERM_PROGRAM: "Apple_Terminal" });
  }
  while (found.length < commands.length) {
    await Bun.sleep(1);
  }
  expect(found.map((event) => event.processIdentifier)).toEqual(commands.map(() => process.pid));
  expect(found.map((event) => event.workingDirectory)).toEqual(
    commands.map(() => "/workspace/demo"),
  );
  expect(found.map((event) => event.terminal?.program)).toEqual(
    eventNames.map((eventName) =>
      eventName === "UserPromptSubmit" ? "Apple_Terminal" : undefined,
    ),
  );
  stopListening();
});
