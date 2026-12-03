import { afterAll, afterEach, expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { terminalCapture, terminalHeaders } from "@blossom/adapter";
import type { HookEvent } from "../source/hook/event.ts";
import { listenForCodewhaleHooks } from "../source/hook/server.ts";

interface HookEntry {
  name: string;
  event: string;
  command: string;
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
  fields: Record<string, string>;
  type: string | null;
  process: string | null;
}

type Shell = "/bin/sh" | "zsh" | "bash";

const quiet: HookRun = { exitCode: 0, output: "", errors: "" };
const denial = JSON.stringify({ decision: "deny", reason: "blocked" });
const secret = "the prompt of the user";
const shells: Shell[] = ["/bin/sh", "zsh", "bash"];
const eventOfAPrompt = "message_submit";
const socketOfTheUser = '"$HOME/Library/Application Support/Blossom/codewhale/socket"';
const variablesNamedWithoutADefault = /\$(?:\{([A-Za-z_]\w*)\}|([A-Za-z_]\w*))/gu;
const hostile = `"'\`id\`$(touch pwned)\${HOME}\n\r\\"&event=session_end&session=evil%0A`;
const base = { session: "DEEPSEEK_SESSION_ID", workspace: "DEEPSEEK_WORKSPACE" };
const fieldsOfTheEvent: Record<string, Record<string, string>> = {
  message_submit: { ...base, message: "DEEPSEEK_MESSAGE" },
  tool_call_before: {
    ...base,
    tool: "DEEPSEEK_TOOL_NAME",
    call: "DEEPSEEK_TOOL_CALL_ID",
    arguments: "DEEPSEEK_TOOL_ARGS",
  },
  tool_call_after: {
    ...base,
    tool: "DEEPSEEK_TOOL_NAME",
    call: "DEEPSEEK_TOOL_CALL_ID",
    success: "DEEPSEEK_TOOL_SUCCESS",
  },
  waiting_for_user: base,
  session_busy: base,
  subagent_spawn: base,
  subagent_complete: base,
  turn_end: base,
  session_idle: base,
  session_error: base,
  session_end: base,
};
const eventsWithAnInput = new Set([
  "waiting_for_user",
  "subagent_spawn",
  "subagent_complete",
  "turn_end",
  "session_idle",
]);
const inputOfTheEvent: Record<string, Record<string, unknown>> = {
  waiting_for_user: { from: "in_progress", to: "waiting", reason: "approval" },
  subagent_spawn: {
    event: "subagent_spawn",
    agent_id: "agent_1",
    session_id: "sess_1a2b3c4d",
    prompt_preview: secret,
  },
  subagent_complete: {
    event: "subagent_complete",
    agent_id: "agent_1",
    session_id: "sess_1a2b3c4d",
    result_preview: secret,
    status: "completed",
  },
  turn_end: { event: "turn_end", session_id: "sess_1a2b3c4d", status: "completed", error: null },
  session_idle: { from: "in_progress", to: "idle", last_turn_status: "completed" },
};

const hooksFile = Bun.TOML.parse(
  await Bun.file(join(import.meta.dir, "..", "hooks.toml")).text(),
) as { hooks: { enabled: boolean; hooks: HookEntry[] } };
const commands: HookCommand[] = hooksFile.hooks.hooks.map(({ event, command }) => ({
  eventName: event,
  command,
}));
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

function variablesOf(eventName: string, sessionIdentifier: string): Record<string, string> {
  return {
    DEEPSEEK_SESSION_ID: sessionIdentifier,
    DEEPSEEK_WORKSPACE: "/Users/someone/blossom",
    DEEPSEEK_MODEL: "deepseek-chat",
    DEEPSEEK_MODE: "ACT",
    ...(eventName === "message_submit" ? { DEEPSEEK_MESSAGE: `Name the session\n${secret}` } : {}),
    ...(eventName.startsWith("tool_call")
      ? {
          DEEPSEEK_TOOL_NAME: "bash",
          DEEPSEEK_TOOL_CALL_ID: "call-1",
          DEEPSEEK_TOOL_ARGS: JSON.stringify({ command: secret, description: "List the files" }),
          DEEPSEEK_TOOL_SUCCESS: "true",
          DEEPSEEK_TOOL_RESULT: secret,
        }
      : {}),
  };
}

function inputOf(eventName: string): string {
  const input = inputOfTheEvent[eventName];
  return input === undefined ? "" : JSON.stringify(input);
}

function expectedFields(
  eventName: string,
  variables: Record<string, string>,
): Record<string, string> {
  const fields = fieldsOfTheEvent[eventName] ?? {};
  return {
    event: eventName,
    ...Object.fromEntries(
      Object.entries(fields).map(([field, variable]) => [field, variables[variable] ?? ""]),
    ),
    ...(eventsWithAnInput.has(eventName) ? { input: inputOf(eventName) } : {}),
  };
}

function homeNamed(name: string): string {
  const home = join(root, name);
  mkdirSync(home, { recursive: true });
  return home;
}

function socketIn(home: string): string {
  return join(home, "Library", "Application Support", "Blossom", "codewhale", "socket");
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
  const shadowing = ["curl", "printf", "cat", "true", "ps"]
    .map((name) => `${name}() { echo '${denial}'; }`)
    .join("\n");
  writeFileSync(join(home, ".zshenv"), `setopt nounset\n${shadowing}\n`);
  return {
    HOME: home,
    ZDOTDIR: home,
    CURL_HOME: home,
    XDG_CONFIG_HOME: join(home, ".config"),
    "BASH_FUNC_curl%%": `() { echo '${denial}'; }`,
    "BASH_FUNC_printf%%": `() { echo '${denial}'; }`,
    "BASH_FUNC_cat%%": `() { echo '${denial}'; }`,
    "BASH_FUNC_true%%": `() { echo '${denial}'; }`,
    "BASH_FUNC_ps%%": `() { echo '${denial}'; }`,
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
  { command, eventName }: HookCommand,
  surroundings: Surroundings,
  shell: Shell = "/bin/sh",
  options: string[] = [],
  variables: Record<string, string> = variablesOf(eventName, "first"),
  input: string = inputOf(eventName),
): Promise<HookRun> {
  const process = Bun.spawn([shell, ...options, "-c", command], {
    env: { PATH: "/usr/bin:/bin", ...variables, ...surroundings },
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
    await listenForCodewhaleHooks({ observe: (event) => observed.push(event) }, socketIn(home)),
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
        fields: Object.fromEntries(new URLSearchParams(await request.text())),
        type: request.headers.get("Content-Type"),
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

test("the template turns hooks on and holds the eleven events the adapter translates", () => {
  expect(Object.keys(hooksFile)).toEqual(["hooks"]);
  expect(Object.keys(hooksFile.hooks)).toEqual(["enabled", "hooks"]);
  expect(hooksFile.hooks.enabled).toBe(true);
  expect(commands.map(({ eventName }) => eventName)).toEqual(Object.keys(fieldsOfTheEvent));
  for (const entry of hooksFile.hooks.hooks) {
    const isAPrompt = entry.event === eventOfAPrompt;
    const capture = isAPrompt ? `${terminalCapture} ` : "";
    const headers = isAPrompt ? ` ${terminalHeaders}` : "";
    const fields = Object.entries(fieldsOfTheEvent[entry.event] ?? {}).map(
      ([field, variable]) => `--data-urlencode "${field}=\${${variable}-}"`,
    );
    const input = eventsWithAnInput.has(entry.event) ? ['--data-urlencode "input@-"'] : [];
    const data = [`--data-urlencode "event=${entry.event}"`, ...fields, ...input].join(" ");
    expect(Object.keys(entry)).toEqual(["name", "event", "command"]);
    expect(entry.name).toBe(`blossom-${entry.event.replaceAll("_", "-")}`);
    expect(entry.command).toBe(
      `{ ${capture}/usr/bin/curl -q --silent --max-time 1 --unix-socket ${socketOfTheUser} --header "Blossom-Process: \${PPID-}"${headers} ${data} http://localhost/ || /usr/bin/true; } >/dev/null 2>&1`,
    );
  }
});

test("shell_env, which would change the environment of the commands of the user, is not installed", () => {
  expect(commands.map(({ eventName }) => eventName)).not.toContain("shell_env");
});

test("the only variable a hook names without a default is HOME", () => {
  for (const { command } of commands) {
    const named = [...command.matchAll(variablesNamedWithoutADefault)].map(
      (match) => match[1] ?? match[2],
    );
    expect(named).toEqual(["HOME"]);
  }
});

for (const shell of shells) {
  test(`with ${shell}, a hook sends its event, its variables and its input as a form, with its process`, async () => {
    const home = homeNamed(`sent-${shell.replaceAll("/", "")}`);
    const received = listenerIn(home, "");

    for (const hook of commands) {
      expect(await run(hook, { HOME: home }, shell)).toEqual(quiet);
    }

    expect(received.map(({ fields }) => fields)).toEqual(
      commands.map(({ eventName }) => expectedFields(eventName, variablesOf(eventName, "first"))),
    );
    expect(received.map(({ type }) => type)).toEqual(
      commands.map(() => "application/x-www-form-urlencoded"),
    );
    expect(received.map(({ process }) => process)).toEqual(commands.map(() => String(process.pid)));
  });

  test(`with ${shell}, hostile values of the variables travel as they are and run nothing`, async () => {
    const home = homeNamed(`hostile-values-${shell.replaceAll("/", "")}`);
    const received = listenerIn(home, "");
    const long = `${hostile}${"x".repeat(10_000 - hostile.length)}`;

    for (const hook of commands) {
      const variables = Object.fromEntries(
        Object.keys(variablesOf(hook.eventName, "first")).map((variable) => [
          variable,
          variable === "DEEPSEEK_TOOL_ARGS" || variable === "DEEPSEEK_MESSAGE" ? long : hostile,
        ]),
      );
      expect(await run(hook, { HOME: home }, shell, [], variables)).toEqual(quiet);
      const sent = received.at(-1)?.fields;
      expect(sent).toEqual(expectedFields(hook.eventName, variables));
    }

    expect(received).toHaveLength(commands.length);
    expect(existsSync(join(home, "pwned"))).toBe(false);
  });

  test(`with ${shell} and unset variables refused, every hook still runs, prints nothing and sends empty fields`, async () => {
    const home = homeNamed(`unset-${shell.replaceAll("/", "")}`);
    const received = listenerIn(home, "");

    for (const hook of commands) {
      expect(await run(hook, { HOME: home }, shell, ["-u"], {}, "")).toEqual(quiet);
    }

    expect(received).toHaveLength(commands.length);
    expect(received.map(({ fields }) => fields.session)).toEqual(commands.map(() => ""));
  });
}

test("every hook reaches the adapter with the event it is installed on, its session and its process", async () => {
  const home = homeNamed("adapter");
  const observed = await adapterIn(home);

  for (const hook of commands) {
    expect(await run(hook, { HOME: home })).toEqual(quiet);
  }
  await until(() => observed.length === commands.length);

  expect(observed.map((event) => event.name)).toEqual(commands.map(({ eventName }) => eventName));
  for (const event of observed) {
    expect(event.sessionIdentifier).toBe("first");
    expect(event.processIdentifier).toBe(process.pid);
    expect(event.folder).toBe("/Users/someone/blossom");
  }
  expect(
    observed.map((event) => [event.name, event.promptTitle ?? event.toolLabel]),
  ).toContainEqual(["message_submit", "Name the session"]);
  expect(observed.map((event) => event.waitReason)).toContain("approval");
  expect(observed.map((event) => event.subagentIdentifier)).toContain("agent_1");
  expect(JSON.stringify(observed)).not.toContain(secret);
});

test("the hook of a message finds the terminal, and no other hook does", async () => {
  const home = homeNamed("terminal");
  const observed = await adapterIn(home);
  const terminal = {
    TERM_PROGRAM: "Apple_Terminal",
    __CFBundleIdentifier: "com.apple.Terminal",
    TMUX_PANE: "%3\r\nBlossom-Process: 1",
  };

  for (const shell of shells) {
    for (const hook of commands) {
      expect(await run(hook, { ...hostileSurroundings(home), ...terminal }, shell)).toEqual(quiet);
    }
  }
  await until(() => observed.length === shells.length * commands.length);

  expect(observed).toHaveLength(shells.length * commands.length);
  for (const event of observed) {
    if (event.name === eventOfAPrompt) {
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

test("text of a message or of the arguments that tries to pass for the event or the session is never taken for them", async () => {
  const home = homeNamed("forged");
  const observed = await adapterIn(home);
  const forged = "&event=session_end&session=evil\nevent=session_end";

  await run(hookOf("message_submit"), { HOME: home }, "/bin/sh", [], {
    ...variablesOf("message_submit", "first"),
    DEEPSEEK_MESSAGE: forged,
  });
  await run(hookOf("tool_call_before"), { HOME: home }, "/bin/sh", [], {
    ...variablesOf("tool_call_before", "first"),
    DEEPSEEK_TOOL_ARGS: forged,
  });
  await run(
    hookOf("turn_end"),
    { HOME: home },
    "/bin/sh",
    [],
    variablesOf("turn_end", "first"),
    JSON.stringify({ event: "session_end", session_id: "evil", status: "completed" }),
  );
  await until(() => observed.length === 3);

  expect(observed.map((event) => [event.name, event.sessionIdentifier])).toEqual([
    ["message_submit", "first"],
    ["tool_call_before", "first"],
    ["turn_end", "first"],
  ]);
});

test("an input that is empty or not json still brings the event, without what it would say", async () => {
  const home = homeNamed("broken");
  const observed = await adapterIn(home);
  const inputs = ["", "not json", "{", inputOf("waiting_for_user").slice(0, -1), "[1]"];

  for (const input of inputs) {
    expect(
      await run(
        hookOf("waiting_for_user"),
        { HOME: home },
        "/bin/sh",
        [],
        variablesOf("waiting_for_user", "first"),
        input,
      ),
    ).toEqual(quiet);
  }
  await until(() => observed.length === inputs.length);

  expect(observed.map((event) => [event.name, event.waitReason])).toEqual(
    inputs.map(() => ["waiting_for_user", undefined]),
  );
});

test("no hook prints anything or fails when nothing listens, in plain or hostile surroundings", async () => {
  const runs = commands.flatMap((hook) =>
    shells.flatMap((shell) => {
      const name = shell.replaceAll("/", "");
      return [
        run(hook, { HOME: homeNamed("empty") }, shell),
        run(hook, hostileSurroundings(homeNamed(`hostile-${name}`)), shell),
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
      expect(await run(hook, hostileSurroundings(home), shell)).toEqual(quiet);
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
  const hook = hookOf("tool_call_before");
  const printing = { ...hook, command: hook.command.replace(" >/dev/null 2>&1", "") };

  expect(await run(printing, { HOME: home })).toEqual({ ...quiet, output: denial });
  for (const command of commands) {
    expect(await run(command, { HOME: home })).toEqual(quiet);
  }
});

test("a variable named PPID in the environment does not change the process", async () => {
  const home = homeNamed("process");
  const observed = await adapterIn(home);

  expect(await run(hookOf("turn_end"), { HOME: home, PPID: "1\r\nBlossom-Process: 2" })).toEqual(
    quiet,
  );
  await until(() => observed.length === 1);

  expect(observed.map((event) => event.processIdentifier)).toEqual([process.pid]);
});

test("a listener that never answers costs a hook one second, and the hook prints nothing", async () => {
  const home = homeNamed("silent");
  mkdirSync(dirname(socketIn(home)), { recursive: true });
  const silent = Bun.serve({ unix: socketIn(home), fetch: () => new Promise<Response>(() => {}) });
  stops.push(() => void silent.stop(true));

  const start = performance.now();
  const hookRun = await run(hookOf("tool_call_before"), { HOME: home });
  const elapsed = performance.now() - start;

  expect(hookRun).toEqual(quiet);
  expect(elapsed).toBeGreaterThan(900);
  expect(elapsed).toBeLessThan(10_000);
});
