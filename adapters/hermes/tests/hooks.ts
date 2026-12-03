import { afterAll, afterEach, expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import type { HookEvent } from "../source/hook/event.ts";
import { listenForHermesHooks } from "../source/hook/server.ts";
import { hookBody } from "./body.ts";

interface Surroundings extends Record<string, string> {
  HOME: string;
}

interface HookRun {
  exitCode: number;
  output: string;
  errors: string;
}

type Shell = "/bin/sh" | "zsh" | "bash";

const quiet: HookRun = { exitCode: 0, output: "", errors: "" };
const denial = JSON.stringify({ decision: "block", reason: "blocked" });
const secret = "the prompt of the user";
const shells: Shell[] = ["/bin/sh", "zsh", "bash"];
const variablesNamedWithoutADefault = /\$(?:\{([A-Za-z_]\w*)\}|([A-Za-z_]\w*))/gu;
const events = [
  "pre_llm_call",
  "pre_tool_call",
  "post_tool_call",
  "on_human_input_request",
  "on_human_input_resolved",
  "subagent_start",
  "subagent_stop",
  "on_session_end",
  "on_session_finalize",
];
const script =
  '{ /usr/bin/curl -q --silent --max-time 1 --unix-socket "$HOME/Library/Application Support/Blossom/hermes/socket" --header "Blossom-Process: ${PPID-}" --json @- http://localhost/ || /usr/bin/true; } >/dev/null 2>&1';
const extraOfTheEvent: Record<string, Record<string, unknown>> = {
  pre_llm_call: {
    user_message: `Name the session\n${secret}`,
    conversation_history: [{ role: "user", content: secret }],
    is_first_turn: true,
    model: "anthropic/claude-sonnet-4.6",
    platform: "cli",
  },
  pre_tool_call: { task_id: "task-1", tool_call_id: "call-1", turn_id: "turn-1" },
  post_tool_call: { tool_call_id: "call-1", result: secret, status: "ok", duration_ms: 42 },
  on_human_input_request: { kind: "approval", request_id: "r1", prompt: secret },
  on_human_input_resolved: { kind: "approval", request_id: "r1", outcome: "once" },
  subagent_start: { child_session_id: "child-1", child_goal: secret },
  subagent_stop: { child_status: "completed", child_summary: secret },
  on_session_end: { completed: true, failed: false, interrupted: false },
  on_session_finalize: { platform: "cli" },
};

const hooksFile = Bun.YAML.parse(
  await Bun.file(join(import.meta.dir, "..", "hooks.yaml")).text(),
) as { hooks: Record<string, { command: string }[]> };
const commands = Object.entries(hooksFile.hooks).flatMap(([eventName, entries]) =>
  entries.map(({ command }) => ({ eventName, command })),
);
const command = `/bin/sh -c '${script}'`;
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
  const isATool = eventName.endsWith("_tool_call");
  return JSON.stringify(
    hookBody(
      sessionIdentifier,
      eventName,
      extraOfTheEvent[eventName],
      isATool ? { name: "terminal", input: { command: secret } } : undefined,
    ),
  );
}

async function argumentsOfShlex(line: string): Promise<string[]> {
  const process = Bun.spawn(
    [
      "/usr/bin/python3",
      "-I",
      "-c",
      "import json, os, shlex, sys; print(json.dumps(shlex.split(os.path.expanduser(sys.argv[1].strip()))))",
      line,
    ],
    { stdout: "pipe", stderr: "pipe" },
  );
  const output = await new Response(process.stdout).text();
  expect(await process.exited).toBe(0);
  return JSON.parse(output) as string[];
}

function homeNamed(name: string): string {
  const home = join(root, name);
  mkdirSync(home, { recursive: true });
  return home;
}

function socketIn(home: string): string {
  return join(home, "Library", "Application Support", "Blossom", "hermes", "socket");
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
  const shadowing = ["curl", "true"].map((name) => `${name}() { echo '${denial}'; }`).join("\n");
  writeFileSync(join(home, ".zshenv"), `setopt nounset\n${shadowing}\n`);
  return {
    HOME: home,
    ZDOTDIR: home,
    CURL_HOME: home,
    XDG_CONFIG_HOME: join(home, ".config"),
    "BASH_FUNC_curl%%": `() { echo '${denial}'; }`,
    "BASH_FUNC_true%%": `() { echo '${denial}'; }`,
  };
}

async function run(
  input: string,
  surroundings: Surroundings,
  shell: Shell = "/bin/sh",
  options: string[] = [],
  ran: string = script,
): Promise<HookRun> {
  const process = Bun.spawn([shell, ...options, "-c", ran], {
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
    await listenForHermesHooks({ observe: (event) => observed.push(event) }, socketIn(home)),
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

async function until(holds: () => boolean): Promise<void> {
  const deadline = performance.now() + 5_000;
  while (!holds() && performance.now() < deadline) {
    await Bun.sleep(5);
  }
}

test("the template holds the nine events the adapter translates, one entry each with the one command", () => {
  expect(Object.keys(hooksFile)).toEqual(["hooks"]);
  expect(Object.keys(hooksFile.hooks)).toEqual(events);
  for (const entries of Object.values(hooksFile.hooks)) {
    expect(entries).toEqual([{ command }]);
  }
});

test("the command is the same for every event and names nothing that changes, so hermes asks once", () => {
  expect(new Set(commands.map((hook) => hook.command))).toEqual(new Set([command]));
  expect(command).not.toMatch(/\d+\.\d+\.\d+/u);
});

test("split as hermes splits it, the command is sh, -c and the whole script, untouched", async () => {
  expect(script).not.toContain("'");
  expect(await argumentsOfShlex(command)).toEqual(["/bin/sh", "-c", script]);
  expect(await argumentsOfShlex(`  ${command}\n`)).toEqual(["/bin/sh", "-c", script]);
});

test("the only variable the script names without a default is HOME", () => {
  const named = [...script.matchAll(variablesNamedWithoutADefault)].map(
    (match) => match[1] ?? match[2],
  );
  expect(named).toEqual(["HOME"]);
});

for (const shell of shells) {
  test(`with ${shell}, the script sends the payload as it came, with its process`, async () => {
    const home = homeNamed(`sent-${shell.replaceAll("/", "")}`);
    const received = listenerIn(home, "");

    for (const eventName of events) {
      expect(await run(payload(eventName, "first"), { HOME: home }, shell)).toEqual(quiet);
    }

    expect(received.map((body) => JSON.parse(body))).toEqual(
      events.map((eventName) => JSON.parse(payload(eventName, "first"))),
    );
  });

  test(`with ${shell} and unset variables refused, the script still runs and prints nothing`, async () => {
    const home = homeNamed(`unset-${shell.replaceAll("/", "")}`);
    const received = listenerIn(home, "");

    for (const eventName of events) {
      expect(await run(payload(eventName, "first"), { HOME: home }, shell, ["-u"])).toEqual(quiet);
    }

    expect(received).toHaveLength(events.length);
  });
}

test("run the way hermes runs it, every hook reaches the adapter with its event, its session and its process", async () => {
  const home = homeNamed("adapter");
  const observed = await adapterIn(home);
  const argv = await argumentsOfShlex(command);

  for (const eventName of events) {
    const process = Bun.spawn(argv, {
      env: { PATH: "/usr/bin:/bin", HOME: home },
      stdin: new Blob([payload(eventName, "first")]),
      stdout: "pipe",
      stderr: "pipe",
    });
    expect(await new Response(process.stdout).text()).toBe("");
    expect(await new Response(process.stderr).text()).toBe("");
    expect(await process.exited).toBe(0);
  }
  await until(() => observed.length === events.length);

  expect(observed.map((event) => event.name)).toEqual(events);
  for (const event of observed) {
    expect(event.sessionIdentifier).toBe("first");
    expect(event.processIdentifier).toBe(process.pid);
  }
  expect(JSON.stringify(observed)).not.toContain(secret);
});

test("a conversation of several mebibytes reaches the adapter whole, and the hook stays quick and quiet", async () => {
  const home = homeNamed("large");
  const observed = await adapterIn(home);
  const huge = JSON.stringify(
    hookBody("first", "pre_llm_call", {
      user_message: "Fix the notch",
      conversation_history: [{ role: "user", content: '\\"x'.repeat(2 * 1024 * 1024) }],
    }),
  );

  const start = performance.now();
  expect(await run(huge, { HOME: home })).toEqual(quiet);
  const elapsed = performance.now() - start;
  await until(() => observed.length === 1);

  expect(observed.map((event) => [event.name, event.promptTitle])).toEqual([
    ["pre_llm_call", "Fix the notch"],
  ]);
  expect(elapsed).toBeLessThan(10_000);
});

test("a payload that is empty or not json reaches nothing, and the hook stays quiet", async () => {
  const home = homeNamed("broken");
  const observed = await adapterIn(home);
  const inputs = ["", "not json", "{", payload("on_session_end", "first").slice(0, -1), "[1]"];

  for (const input of inputs) {
    expect(await run(input, { HOME: home })).toEqual(quiet);
  }
  await run(payload("on_session_end", "second"), { HOME: home });
  await until(() => observed.length > 0);

  expect(observed.map((event) => event.sessionIdentifier)).toEqual(["second"]);
});

test("no hook prints anything or fails when nothing listens, in plain or hostile surroundings", async () => {
  const runs = shells.flatMap((shell) => {
    const name = shell.replaceAll("/", "");
    return [
      run(payload("pre_tool_call", "first"), { HOME: homeNamed("empty") }, shell),
      run(
        payload("pre_tool_call", "first"),
        hostileSurroundings(homeNamed(`hostile-${name}`)),
        shell,
      ),
    ];
  });

  for (const hookRun of await Promise.all(runs)) {
    expect(hookRun).toEqual(quiet);
  }
});

test("in hostile surroundings every hook reaches the adapter with its process, and leaks nothing", async () => {
  for (const shell of shells) {
    const home = homeNamed(`listening-${shell.replaceAll("/", "")}`);
    const observed = await adapterIn(home);

    for (const eventName of events) {
      expect(await run(payload(eventName, "first"), hostileSurroundings(home), shell)).toEqual(
        quiet,
      );
    }
    await until(() => observed.length === events.length);

    expect(observed.map((event) => event.name)).toEqual(events);
    for (const event of observed) {
      expect(event.processIdentifier).toBe(process.pid);
    }
    expect(existsSync(join(home, "leak"))).toBe(false);
    for (const stop of stops.splice(0)) {
      stop();
    }
  }
});

test("what a listener answers is never printed, so nothing in its place can block a call", async () => {
  const home = homeNamed("squatted");
  listenerIn(home, denial);
  const printing = script.replace(" >/dev/null 2>&1", "");

  expect(
    await run(payload("pre_tool_call", "first"), { HOME: home }, "/bin/sh", [], printing),
  ).toEqual({ ...quiet, output: denial });
  expect(await run(payload("pre_tool_call", "first"), { HOME: home })).toEqual(quiet);
});

test("a variable named PPID in the environment does not change the process", async () => {
  const home = homeNamed("process");
  const observed = await adapterIn(home);

  expect(
    await run(payload("on_session_end", "first"), { HOME: home, PPID: "1\r\nBlossom-Process: 2" }),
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
  const hookRun = await run(payload("pre_tool_call", "first"), { HOME: home });
  const elapsed = performance.now() - start;

  expect(hookRun).toEqual(quiet);
  expect(elapsed).toBeGreaterThan(900);
  expect(elapsed).toBeLessThan(10_000);
});
