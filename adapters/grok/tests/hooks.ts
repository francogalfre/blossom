import { afterAll, afterEach, expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { terminalCapture, terminalHeaders } from "@blossom/adapter";
import type { HookEvent } from "../source/hook/event.ts";
import { listenForGrokHooks } from "../source/hook/server.ts";
import { payloadOf } from "./body.ts";

interface HookHandler {
  type: string;
  command: string;
}

interface HooksFile {
  hooks: Record<string, { hooks: HookHandler[] }[]>;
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
const socketOfTheUser = '"$HOME/Library/Application Support/Blossom/grok/socket"';
const variablesGrokChecksBeforeAHookRuns = /\$(?:\{([A-Za-z_]\w*)\}|([A-Za-z_]\w*))/gu;
const fieldsOfTheEvent: Record<string, Record<string, unknown>> = {
  UserPromptSubmit: { promptId: "turn-1", prompt: `Name the session\n${secret}` },
  PreToolUse: {
    promptId: "turn-1",
    toolName: "run_terminal_command",
    toolUseId: "call-1",
    toolInput: { command: secret, description: "List the files" },
    toolInputTruncated: false,
  },
  PostToolUse: {
    promptId: "turn-1",
    toolName: "run_terminal_command",
    toolUseId: "call-1",
    toolInput: { command: secret },
    toolResult: { type: "Bash", output_for_prompt: secret },
    tool_response: { type: "Bash", output_for_prompt: secret },
    isBackgrounded: false,
  },
  PostToolUseFailure: {
    promptId: "turn-1",
    toolName: "linear__save_issue",
    toolUseId: "call-2",
    toolInput: { title: secret },
    error: secret,
    isInterrupt: false,
  },
  PermissionDenied: {
    promptId: "turn-1",
    toolName: "run_terminal_command",
    toolUseId: "call-3",
    toolInput: { command: secret },
  },
  Notification: { notificationType: "permission_prompt", message: secret, level: "info" },
  SubagentStart: { subagentId: "child-1", subagentType: "explore", description: secret },
  SubagentStop: {
    phase: "gate",
    subagentId: "child-1",
    subagentType: "explore",
    stopHookActive: false,
    lastAssistantMessage: secret,
  },
  Stop: {
    promptId: "turn-1",
    reason: "end_turn",
    stopHookActive: false,
    lastAssistantMessage: secret,
    backgroundTasks: [],
    sessionCrons: [],
  },
  StopFailure: { promptId: "turn-1", error: "rate_limit", errorDetails: secret },
  StopCancelled: {
    promptId: "turn-1",
    reason: "user_interrupt",
    cancelledBy: "user",
    cancelTrigger: "ctrl_c",
    lastAssistantMessage: secret,
  },
  SessionEnd: { reason: "shutdown" },
};

const hooksFile: HooksFile = await Bun.file(join(import.meta.dir, "..", "hooks.json")).json();
const commands: HookCommand[] = Object.entries(hooksFile.hooks).flatMap(([eventName, groups]) =>
  groups.flatMap((group) => group.hooks.map(({ command }) => ({ eventName, command }))),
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

function payload(eventName: string, sessionIdentifier: string): string {
  return JSON.stringify(payloadOf(sessionIdentifier, eventName, fieldsOfTheEvent[eventName]));
}

function homeNamed(name: string): string {
  const home = join(root, name);
  mkdirSync(home, { recursive: true });
  return home;
}

function socketIn(home: string): string {
  return join(home, "Library", "Application Support", "Blossom", "grok", "socket");
}

function grokSurroundings(home: string): Surroundings {
  return {
    HOME: home,
    GROK_HOOK_EVENT: "pre_tool_use",
    GROK_HOOK_NAME: "blossom:pre_tool_use[0].hooks[0]",
    GROK_SESSION_ID: "first",
    GROK_WORKSPACE_ROOT: home,
    CLAUDE_PROJECT_DIR: home,
  };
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
    ...grokSurroundings(home),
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
    await listenForGrokHooks({ observe: (event) => observed.push(event) }, socketIn(home)),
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

test("the hooks file holds the twelve events the adapter translates, one group and command each", () => {
  expect(Object.keys(hooksFile)).toEqual(["hooks"]);
  expect(Object.keys(hooksFile.hooks)).toEqual([
    "UserPromptSubmit",
    "PreToolUse",
    "PostToolUse",
    "PostToolUseFailure",
    "PermissionDenied",
    "Notification",
    "SubagentStart",
    "SubagentStop",
    "Stop",
    "StopFailure",
    "StopCancelled",
    "SessionEnd",
  ]);
  for (const [eventName, groups] of Object.entries(hooksFile.hooks)) {
    expect(groups).toHaveLength(1);
    expect(Object.keys(groups[0] ?? {})).toEqual(["hooks"]);
    expect(groups[0]?.hooks).toEqual([
      {
        type: "command",
        command: `{ ${eventName === "UserPromptSubmit" ? `${terminalCapture} ` : ""}{ /usr/bin/printf '{"event":"${eventName}","payload":'; /bin/cat; /usr/bin/printf '}'; } | /usr/bin/curl -q --silent --max-time 1 --unix-socket ${socketOfTheUser} --header "Blossom-Process: \${PPID-}"${eventName === "UserPromptSubmit" ? ` ${terminalHeaders}` : ""} --json @- http://localhost/ || /usr/bin/true; } >/dev/null 2>&1`,
      },
    ]);
  }
});

test("the only variable a hook names without a default is HOME, so Grok always runs it", () => {
  for (const { command } of commands) {
    const named = [...command.matchAll(variablesGrokChecksBeforeAHookRuns)].map(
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
      expect(
        await run(hook, payload(hook.eventName, "first"), grokSurroundings(home), shell),
      ).toEqual(quiet);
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

test("with HOME written into the command, as Grok does when it loads the file, a hook still arrives", async () => {
  const home = homeNamed("expanded");
  const observed = await adapterIn(home);
  const hook = hookOf("Stop");
  const expanded = { ...hook, command: hook.command.replace("$HOME", home) };

  expect(await run(expanded, payload("Stop", "first"), grokSurroundings(home))).toEqual(quiet);
  await until(() => observed.length === 1);

  expect(observed.map((event) => [event.name, event.reason])).toEqual([["Stop", "end_turn"]]);
});

test("every hook reaches the adapter with the event it is installed on, its session and its process", async () => {
  const home = homeNamed("adapter");
  const observed = await adapterIn(home);

  for (const hook of commands) {
    expect(await run(hook, payload(hook.eventName, "first"), grokSurroundings(home))).toEqual(
      quiet,
    );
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
  const forgedTail = `"},"event":"SessionEnd","payload":{"sessionId":"evil"}}`;

  await run(
    hookOf("UserPromptSubmit"),
    JSON.stringify(payloadOf("first", "UserPromptSubmit", { prompt: forgedTail })),
    grokSurroundings(home),
  );
  await run(
    hookOf("PreToolUse"),
    JSON.stringify(
      payloadOf("first", "PreToolUse", {
        toolName: "run_terminal_command",
        toolInput: { event: "SessionEnd", sessionId: "evil" },
      }),
    ),
    grokSurroundings(home),
  );
  await until(() => observed.length === 2);

  expect(observed.map((event) => [event.name, event.sessionIdentifier])).toEqual([
    ["UserPromptSubmit", "first"],
    ["PreToolUse", "first"],
  ]);
});

test("a payload of several mebibytes reaches the adapter whole, and the hook stays quick and quiet", async () => {
  const home = homeNamed("large");
  const observed = await adapterIn(home);
  const huge = payloadOf("first", "PostToolUse", {
    toolName: "read_file",
    toolUseId: "call-1",
    toolInput: { target_file: "big.log" },
    toolResult: '\\"x'.repeat(2 * 1024 * 1024),
  });

  const start = performance.now();
  expect(await run(hookOf("PostToolUse"), JSON.stringify(huge), grokSurroundings(home))).toEqual(
    quiet,
  );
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
  const inputs = ["", "not json", "{", payload("Stop", "first").slice(0, -1), "[1]"];

  for (const input of inputs) {
    expect(await run(hookOf("Stop"), input, grokSurroundings(home))).toEqual(quiet);
  }
  await run(hookOf("Stop"), payload("Stop", "second"), grokSurroundings(home));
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
  const hook = hookOf("PreToolUse");
  const printing = { ...hook, command: hook.command.replace(" >/dev/null 2>&1", "") };

  expect(await run(printing, payload("PreToolUse", "first"), grokSurroundings(home))).toEqual({
    ...quiet,
    output: denial,
  });
  for (const command of commands) {
    expect(await run(command, payload(command.eventName, "first"), grokSurroundings(home))).toEqual(
      quiet,
    );
  }
});

test("a variable named PPID in the environment does not change the process", async () => {
  const home = homeNamed("process");
  const observed = await adapterIn(home);

  expect(
    await run(hookOf("Stop"), payload("Stop", "first"), {
      ...grokSurroundings(home),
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
  const hookRun = await run(hookOf("Stop"), payload("Stop", "first"), grokSurroundings(home));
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
      expect(await run(hook, payload(hook.eventName, "first"), surroundings, shell)).toEqual(quiet);
    }
    await until(() => observed.length === commands.length);

    expect(observed.map((event) => event.name)).toEqual(commands.map(({ eventName }) => eventName));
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
