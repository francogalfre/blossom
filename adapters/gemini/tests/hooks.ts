import { afterAll, afterEach, expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import type { HookEvent } from "../source/hook/event.ts";
import { listenForGeminiCliHooks } from "../source/hook/server.ts";
import { uncapturedPayload } from "./uncaptured.ts";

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
const theCommand =
  '{ /usr/bin/curl -q --silent --max-time 1 --unix-socket "$HOME/Library/Application Support/Blossom/gemini/socket" --header "Blossom-Process: $PPID" --json @- http://localhost/; } >/dev/null 2>&1 || /usr/bin/true';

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
  };
}

async function run(
  { eventName, command }: HookCommand,
  surroundings: Surroundings,
): Promise<HookRun> {
  const shell = Bun.spawn(["bash", "-c", command], {
    env: { PATH: "/usr/bin:/bin", ...surroundings },
    cwd: surroundings.HOME,
    stdin: new Blob([JSON.stringify(uncapturedPayload("first", eventName))]),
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

test("the hooks are the six events the adapter translates, one hook each, named blossom", () => {
  expect(Object.keys(settings.hooks)).toEqual([
    "BeforeAgent",
    "BeforeTool",
    "Notification",
    "AfterTool",
    "AfterAgent",
    "SessionEnd",
  ]);
  for (const groups of Object.values(settings.hooks)) {
    expect(groups).toEqual([
      { hooks: [{ name: "blossom", type: "command", command: theCommand }] },
    ]);
  }
});

test("without -q a curl configuration copies the payload elsewhere, and with it nothing does", async () => {
  const obeyed = homeNamed("obeyed");
  const ignored = homeNamed("ignored");
  await adapterIn(obeyed);
  await adapterIn(ignored);
  const [hook] = commands;
  if (hook === undefined) {
    throw new Error("there is no hook");
  }

  await run({ ...hook, command: hook.command.replace(" -q ", " ") }, hostileSurroundings(obeyed));
  await run(hook, hostileSurroundings(ignored));

  expect(await Bun.file(join(obeyed, "leak")).text()).toContain('"session_id":"first"');
  expect(existsSync(join(ignored, "leak"))).toBe(false);
});

test("no hook prints anything on either stream when nothing listens, whatever the surroundings", async () => {
  const runs = commands.flatMap((command) => [
    run(command, { HOME: homeNamed("empty") }),
    run(command, hostileSurroundings(homeNamed("hostile"))),
  ]);

  for (const hookRun of await Promise.all(runs)) {
    expect(hookRun).toEqual(quiet);
  }
});

test("every hook posts its payload with the process that started its shell, and prints nothing", async () => {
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
  mkdirSync(dirname(socketIn(home)), { recursive: true });
  const squatter = Bun.serve({ unix: socketIn(home), fetch: () => new Response(denial) });
  stops.push(() => void squatter.stop(true));
  const [hook] = commands;
  if (hook === undefined) {
    throw new Error("there is no hook");
  }
  const printing = { ...hook, command: hook.command.replace(" >/dev/null 2>&1", "") };

  expect(await run(printing, { HOME: home })).toEqual({ ...quiet, output: denial });
  for (const command of commands) {
    expect(await run(command, { HOME: home })).toEqual(quiet);
  }
});

test("a variable named PPID in the environment does not change the process", async () => {
  const home = homeNamed("forged");
  const observed = await adapterIn(home);
  const [hook] = commands;
  if (hook === undefined) {
    throw new Error("there is no hook");
  }

  expect(await run(hook, { HOME: home, PPID: "1\r\nBlossom-Process: 2" })).toEqual(quiet);
  await Bun.sleep(10);

  expect(observed.map((event) => event.processIdentifier)).toEqual([process.pid]);
});

test("a listener that never answers costs a hook one second, and the hook prints nothing", async () => {
  const home = homeNamed("silent");
  mkdirSync(dirname(socketIn(home)), { recursive: true });
  const silent = Bun.serve({ unix: socketIn(home), fetch: () => new Promise<Response>(() => {}) });
  stops.push(() => void silent.stop(true));
  const [hook] = commands;
  if (hook === undefined) {
    throw new Error("there is no hook");
  }

  const start = performance.now();
  const hookRun = await run(hook, { HOME: home });
  const elapsed = performance.now() - start;

  expect(hookRun).toEqual(quiet);
  expect(elapsed).toBeGreaterThan(900);
  expect(elapsed).toBeLessThan(3_000);
});
