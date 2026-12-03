import { afterAll, afterEach, expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { terminalCapture, terminalHeaders } from "@blossom/adapter";
import type { HookEvent } from "../source/hook/event.ts";
import { listenForGeminiCliHooks } from "../source/hook/server.ts";

interface HookSettings {
  hooks: Record<string, { hooks: Record<string, unknown>[] }[]>;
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

const quiet: HookRun = { exitCode: 0, output: "", errors: "" };
const denial = JSON.stringify({ decision: "deny", reason: "printed by the configuration" });
const secret = "the prompt of the user";
const longestSessionIdentifier = "a".repeat(64);

const settings: HookSettings = await Bun.file(join(import.meta.dir, "..", "settings.json")).json();
const commands: HookCommand[] = Object.entries(settings.hooks).flatMap(([eventName, groups]) =>
  groups.flatMap((group) =>
    group.hooks.map((hook) => ({ eventName, command: String(hook.command) })),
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

function commandFor(eventName: string): string {
  const isTheFirstOfATurn = eventName === "BeforeAgent";
  const folder = isTheFirstOfATurn ? "${blossom_folder}" : "";
  const body = `{\\"session_id\\":\\"\${GEMINI_SESSION_ID}\\",\\"hook_event_name\\":\\"${eventName}\\"${folder}}`;
  const readFolder = isTheFirstOfATurn
    ? `case \${GEMINI_CWD-} in ''|[!/]*|*[!\\ +,./0123456789@ABCDEFGHIJKLMNOPQRSTUVWXYZ_abcdefghijklmnopqrstuvwxyz~-]*|${"?".repeat(257)}*) blossom_folder=;; *) blossom_folder=",\\"cwd\\":\\"\${GEMINI_CWD}\\"";; esac; `
    : "";
  const capture = isTheFirstOfATurn ? `${terminalCapture} ` : "";
  const headers = isTheFirstOfATurn ? ` ${terminalHeaders}` : "";
  const curl = `${capture}/usr/bin/curl -q --silent --max-time 1 --unix-socket "$HOME/Library/Application Support/Blossom/gemini/socket" --header "Blossom-Process: $PPID"${headers} --json "${body}" http://localhost/`;
  return `{ case \${GEMINI_SESSION_ID-} in ''|*[!0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz._-]*|${"?".repeat(65)}*) ;; *) ${readFolder}${curl} || /usr/bin/true;; esac; } >/dev/null 2>&1`;
}

function homeNamed(name: string): string {
  const home = join(root, name);
  mkdirSync(home, { recursive: true });
  return home;
}

function socketIn(home: string): string {
  return join(home, "Library", "Application Support", "Blossom", "gemini", "socket");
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
  return {
    HOME: home,
    CURL_HOME: home,
    XDG_CONFIG_HOME: join(home, ".config"),
    "BASH_FUNC_curl%%": `() { echo '${denial}'; }`,
    "BASH_FUNC_true%%": `() { echo '${denial}'; }`,
    SHELLOPTS: "xtrace",
    PS4: "$(echo traced >&2)",
  };
}

function firstHook(): HookCommand {
  const [hook] = commands;
  if (hook === undefined) {
    throw new Error("there is no hook");
  }
  return hook;
}

async function run(
  { eventName, command }: HookCommand,
  surroundings: Surroundings,
  sessionIdentifier: string | null = "first",
): Promise<HookRun> {
  const identified = sessionIdentifier === null ? {} : { GEMINI_SESSION_ID: sessionIdentifier };
  const shell = Bun.spawn(["bash", "-c", command], {
    env: { PATH: "/usr/bin:/bin", ...identified, ...surroundings },
    cwd: surroundings.HOME,
    stdin: new Blob([
      JSON.stringify({ session_id: sessionIdentifier, hook_event_name: eventName, prompt: secret }),
    ]),
    stdout: "pipe",
    stderr: "pipe",
  });
  const [output, errors] = await Promise.all([
    new Response(shell.stdout).text(),
    new Response(shell.stderr).text(),
  ]);
  return { exitCode: await shell.exited, output, errors };
}

async function adapterIn(home: string): Promise<HookEvent[]> {
  const observed: HookEvent[] = [];
  stops.push(
    await listenForGeminiCliHooks({ observe: (event) => observed.push(event) }, socketIn(home)),
  );
  return observed;
}

function listenerIn(home: string, answer: string): string[] {
  mkdirSync(dirname(socketIn(home)), { recursive: true });
  const received: string[] = [];
  const server = Bun.serve({
    unix: socketIn(home),
    async fetch(request) {
      received.push(await request.text());
      return new Response(answer);
    },
  });
  stops.push(() => void server.stop(true));
  return received;
}

test("the hooks are the six events the adapter translates, one hook each, named blossom", () => {
  expect(Object.keys(settings.hooks)).toEqual([
    "BeforeAgent",
    "BeforeTool",
    "Notification",
    "AfterTool",
    "AfterAgent",
    "SessionEnd",
  ]);
  for (const [eventName, groups] of Object.entries(settings.hooks)) {
    expect(groups).toEqual([
      { hooks: [{ name: "blossom", type: "command", command: commandFor(eventName) }] },
    ]);
  }
});

test("no command holds a variable that gemini cli replaces in the text before it runs it", () => {
  const replacedByGeminiCli =
    /\$(GEMINI_PROJECT_DIR|GEMINI_CWD|GEMINI_PLANS_DIR|GEMINI_SESSION_ID|CLAUDE_PROJECT_DIR)/;

  for (const { command } of commands) {
    expect(command).not.toMatch(replacedByGeminiCli);
  }
});

test("a hook sends the session and its event and nothing of what gemini cli gave it", async () => {
  const home = homeNamed("sent");
  const received = listenerIn(home, "");

  for (const command of commands) {
    expect(await run(command, { HOME: home })).toEqual(quiet);
  }

  expect(received).toEqual(
    commands.map(({ eventName }) =>
      JSON.stringify({ session_id: "first", hook_event_name: eventName }),
    ),
  );
  expect(received.join("")).not.toContain(secret);
});

test("the first hook of a turn adds its folder only when it is a plain absolute path", async () => {
  const home = homeNamed("folders");
  const received = listenerIn(home, "");
  const accepted = ["/Users/someone/blossom", "/Users/someone/My Project", "/a/b-c_d.e+f@g,h~i"];
  const refused = [
    "",
    "relative/blossom",
    '/a"b',
    "/a\\b",
    "/a\nb",
    "/café",
    "/a$(true)",
    "/a*b",
    `/${"a".repeat(256)}`,
  ];
  const [beforeAgent] = commands.filter(({ eventName }) => eventName === "BeforeAgent");
  if (beforeAgent === undefined) {
    throw new Error("there is no hook for BeforeAgent");
  }

  for (const folder of [...accepted, ...refused]) {
    expect(
      await run(beforeAgent, { HOME: home, LC_ALL: "en_US.UTF-8", GEMINI_CWD: folder }),
    ).toEqual(quiet);
  }

  expect(received.map((body) => JSON.parse(body).cwd)).toEqual([
    ...accepted,
    ...refused.map(() => undefined),
  ]);
});

test("a session identifier that is not a short word of safe characters sends nothing", async () => {
  const home = homeNamed("identifiers");
  const received = listenerIn(home, "");
  const refused = [
    null,
    "",
    "a b",
    'a"b',
    "a'b",
    "a\r\nb",
    "a$b",
    "a/b",
    "café",
    `${longestSessionIdentifier}a`,
  ];
  const accepted = [
    "9f3c2b1e-4d5a-4b6c-8d7e-0f1a2b3c4d5e",
    "my_session.2",
    longestSessionIdentifier,
  ];

  for (const sessionIdentifier of [...refused, ...accepted]) {
    expect(
      await run(firstHook(), { HOME: home, LC_ALL: "en_US.UTF-8" }, sessionIdentifier),
    ).toEqual(quiet);
  }

  expect(received.map((body) => JSON.parse(body).session_id)).toEqual(accepted);
});

test("without -q a curl configuration copies what is sent elsewhere, and with it nothing does", async () => {
  const obeyed = homeNamed("obeyed");
  const ignored = homeNamed("ignored");
  await adapterIn(obeyed);
  await adapterIn(ignored);
  const hook = firstHook();

  await run({ ...hook, command: hook.command.replace(" -q ", " ") }, hostileSurroundings(obeyed));
  await run(hook, hostileSurroundings(ignored));

  expect(await Bun.file(join(obeyed, "leak")).text()).toContain('"session_id":"first"');
  expect(existsSync(join(ignored, "leak"))).toBe(false);
});

test("no hook prints anything on either stream when nothing listens, in these surroundings", async () => {
  const runs = commands.flatMap((command) => [
    run(command, { HOME: homeNamed("empty") }),
    run(command, hostileSurroundings(homeNamed("hostile"))),
  ]);

  for (const hookRun of await Promise.all(runs)) {
    expect(hookRun).toEqual(quiet);
  }
});

test("every hook reaches the adapter with the process that started its shell, and prints nothing", async () => {
  const home = homeNamed("listening");
  const observed = await adapterIn(home);

  for (const command of commands) {
    expect(await run(command, hostileSurroundings(home))).toEqual(quiet);
  }
  await Bun.sleep(10);

  expect(observed.map((event) => event.name)).toEqual(commands.map(({ eventName }) => eventName));
  for (const event of observed) {
    expect(event.sessionIdentifier).toBe("first");
    expect(event.processIdentifier).toBe(process.pid);
  }
  expect(existsSync(join(home, "leak"))).toBe(false);
});

test("what a listener answers is never printed, so nothing in its place can decide", async () => {
  const home = homeNamed("squatted");
  listenerIn(home, denial);
  const hook = firstHook();
  const printing = { ...hook, command: hook.command.replace(" >/dev/null 2>&1", "") };

  expect(await run(printing, { HOME: home })).toEqual({ ...quiet, output: denial });
  for (const command of commands) {
    expect(await run(command, { HOME: home })).toEqual(quiet);
  }
});

test("a variable named PPID in the environment does not change the process", async () => {
  const home = homeNamed("forged");
  const observed = await adapterIn(home);

  expect(await run(firstHook(), { HOME: home, PPID: "1\r\nBlossom-Process: 2" })).toEqual(quiet);
  await Bun.sleep(10);

  expect(observed.map((event) => event.processIdentifier)).toEqual([process.pid]);
});

test("a listener that never answers costs a hook one second, and the hook prints nothing", async () => {
  const home = homeNamed("silent");
  mkdirSync(dirname(socketIn(home)), { recursive: true });
  const silent = Bun.serve({ unix: socketIn(home), fetch: () => new Promise<Response>(() => {}) });
  stops.push(() => void silent.stop(true));

  const start = performance.now();
  const hookRun = await run(firstHook(), { HOME: home });
  const elapsed = performance.now() - start;

  expect(hookRun).toEqual(quiet);
  expect(elapsed).toBeGreaterThan(900);
  expect(elapsed).toBeLessThan(3_000);
});

test("only the first hook of a turn finds the terminal, and the adapter reads it", async () => {
  const home = homeNamed("terminal");
  const observed = await adapterIn(home);
  const terminal = {
    TERM_PROGRAM: "Apple_Terminal",
    __CFBundleIdentifier: "com.apple.Terminal",
    TMUX_PANE: "%3\r\nBlossom-Process: 1",
  };

  for (const command of commands) {
    expect(await run(command, { ...hostileSurroundings(home), ...terminal })).toEqual(quiet);
  }
  await Bun.sleep(10);

  expect(observed.map((event) => event.name)).toEqual(commands.map(({ eventName }) => eventName));
  for (const event of observed) {
    if (event.name === "BeforeAgent") {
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
