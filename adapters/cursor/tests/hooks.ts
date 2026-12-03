import { afterAll, afterEach, expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { terminalCapture, terminalHeaders } from "@blossom/adapter";
import type { HookEvent } from "../source/hook/event.ts";
import { listenForCursorHooks } from "../source/hook/server.ts";

interface HooksFile {
  version: number;
  hooks: Record<string, Record<string, unknown>[]>;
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

type Shell = "zsh" | "bash";

const quiet: HookRun = { exitCode: 0, output: "", errors: "" };
const denial = JSON.stringify({ permission: "deny", user_message: "printed by the configuration" });
const secret = "the prompt of the user";
const shells: Shell[] = ["zsh", "bash"];
const longestSessionIdentifier = "a".repeat(64);
const fieldsOfTheEvent: Record<string, Record<string, unknown>> = {
  beforeSubmitPrompt: { prompt: secret, attachments: [] },
  preToolUse: {
    tool_name: "Shell",
    tool_input: { command: secret },
    tool_use_id: "call-1",
    cwd: "/Users/someone/blossom",
  },
  postToolUse: {
    tool_name: "Shell",
    tool_input: { command: secret },
    tool_output: secret,
    duration: 12,
    tool_use_id: "call-1",
    cwd: "/Users/someone/blossom",
  },
  postToolUseFailure: {
    tool_name: "Shell",
    tool_input: { command: secret },
    error_message: secret,
    failure_type: "error",
    duration: 12,
    tool_use_id: "call-1",
    is_interrupt: false,
  },
  stop: {
    status: "completed",
    loop_count: 0,
    input_tokens: 10,
    output_tokens: 20,
  },
  sessionEnd: {
    reason: "completed",
    duration_ms: 1000,
    is_background_agent: false,
    final_status: "completed",
  },
};
const sentByTheEvent: Record<string, Record<string, string>> = {
  beforeSubmitPrompt: { folder: "/Users/someone/blossom" },
  preToolUse: { tool_name: "Shell" },
  postToolUse: { tool_name: "Shell" },
  postToolUseFailure: { tool_name: "Shell" },
  stop: { status: "completed" },
  sessionEnd: {},
};

const hooksFile: HooksFile = await Bun.file(join(import.meta.dir, "..", "hooks.json")).json();
const commands: HookCommand[] = Object.entries(hooksFile.hooks).flatMap(([eventName, entries]) =>
  entries.map((entry) => ({ eventName, command: String(entry.command) })),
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

function payloadOf(
  eventName: string,
  sessionIdentifier: string,
  fields: Record<string, unknown> = fieldsOfTheEvent[eventName] ?? {},
  folder = "/Users/someone/blossom",
): string {
  return JSON.stringify({
    conversation_id: sessionIdentifier,
    generation_id: "generation",
    model: "a-model",
    ...fields,
    session_id: sessionIdentifier,
    hook_event_name: eventName,
    cursor_version: "2026.03.30-a5d3e17",
    workspace_roots: [folder],
    user_email: "someone@example.com",
    transcript_path: "/Users/someone/.cursor/projects/blossom/agent-transcripts/first.jsonl",
  });
}

function homeNamed(name: string): string {
  const home = join(root, name);
  mkdirSync(home, { recursive: true });
  return home;
}

function socketIn(home: string): string {
  return join(home, "Library", "Application Support", "Blossom", "cursor", "socket");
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
  const shadowing = ["curl", "printf", "head", "sed", "true"]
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
    "BASH_FUNC_sed%%": `() { echo '${denial}'; }`,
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
  payload: string,
  surroundings: Surroundings,
  shell: Shell = "zsh",
  options: string[] = [],
): Promise<HookRun> {
  const evaluated = join(root, `evaluated-${crypto.randomUUID()}`);
  writeFileSync(evaluated, `${command} <<'CURSOR_HOOK_EOF'\n${payload}\nCURSOR_HOOK_EOF`);
  const process = Bun.spawn(
    [shell, ...options, "-c", 'eval "$(/bin/cat "$1")"', "hook", evaluated],
    {
      env: { PATH: "/usr/bin:/bin", ...surroundings },
      cwd: surroundings.HOME,
      stdin: "ignore",
      stdout: "pipe",
      stderr: "pipe",
    },
  );
  const [output, errors] = await Promise.all([
    new Response(process.stdout).text(),
    new Response(process.stderr).text(),
  ]);
  return { exitCode: await process.exited, output, errors };
}

async function adapterIn(home: string): Promise<HookEvent[]> {
  const observed: HookEvent[] = [];
  stops.push(
    await listenForCursorHooks({ observe: (event) => observed.push(event) }, socketIn(home)),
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

test("the hooks file holds the six events the adapter translates, one command each", () => {
  expect(hooksFile.version).toBe(1);
  expect(Object.keys(hooksFile.hooks)).toEqual([
    "beforeSubmitPrompt",
    "preToolUse",
    "postToolUse",
    "postToolUseFailure",
    "stop",
    "sessionEnd",
  ]);
  for (const { eventName, command } of commands) {
    const findsTheTerminal = eventName === "beforeSubmitPrompt";
    const capture = findsTheTerminal ? `${terminalCapture} ` : "";
    const headers = findsTheTerminal ? ` ${terminalHeaders}` : "";
    expect(hooksFile.hooks[eventName]).toHaveLength(1);
    expect(command).toStartWith(
      "{ blossom_body=$(/usr/bin/head -c 1048576 | LC_ALL=C /usr/bin/sed -n -E -e '",
    );
    expect(command).toContain(
      `*) ${capture}/usr/bin/printf '%s' "$blossom_body" | /usr/bin/curl -q --silent --max-time 1 --unix-socket "$HOME/Library/Application Support/Blossom/cursor/socket" --header "Blossom-Process: \${PPID-}"${headers} --json @- http://localhost/ || /usr/bin/true;;`,
    );
    expect(command.includes(terminalCapture)).toBe(findsTheTerminal);
    expect(command).toEndWith(" } >/dev/null 2>&1");
    expect(command.split(`"hook_event_name":"${eventName}"`).length).toBeGreaterThanOrEqual(3);
  }
});

for (const shell of shells) {
  test(`with ${shell}, a hook sends its session, its event and its few fields, and nothing else`, async () => {
    const home = homeNamed(`sent-${shell}`);
    const received = listenerIn(home, "");

    for (const hook of commands) {
      expect(await run(hook, payloadOf(hook.eventName, "first"), { HOME: home }, shell)).toEqual(
        quiet,
      );
    }

    expect(received.map((body) => JSON.parse(body))).toEqual(
      commands.map(({ eventName }) => ({
        session_id: "first",
        hook_event_name: eventName,
        ...sentByTheEvent[eventName],
      })),
    );
    const everything = received.join("");
    expect(everything).not.toContain(secret);
    expect(everything).not.toContain("someone@example.com");
    expect(everything).not.toContain("agent-transcripts");
  });

  test(`with ${shell} and unset variables refused, every hook still runs and prints nothing`, async () => {
    const home = homeNamed(`unset-${shell}`);
    const received = listenerIn(home, "");
    const refusal = shell === "zsh" ? ["-o", "nounset"] : ["-u"];

    for (const hook of commands) {
      expect(
        await run(hook, payloadOf(hook.eventName, "first"), { HOME: home }, shell, refusal),
      ).toEqual(quiet);
    }

    expect(received).toHaveLength(commands.length);
  });
}

test("a hook installed on another event sends nothing", async () => {
  const home = homeNamed("misplaced");
  const received = listenerIn(home, "");

  expect(await run(hookOf("stop"), payloadOf("preToolUse", "first"), { HOME: home })).toEqual(
    quiet,
  );
  expect(await run(hookOf("preToolUse"), payloadOf("stop", "first"), { HOME: home })).toEqual(
    quiet,
  );

  expect(received).toEqual([]);
});

test("a session identifier that is not a short word of safe characters sends nothing", async () => {
  const home = homeNamed("identifiers");
  const received = listenerIn(home, "");
  const refused = ["", "a b", 'a"b', "a'b", "a\r\nb", "a$b", "a/b", "a\\b", "café", "a}b"];
  const accepted = [
    "9f3c2b1e-4d5a-4b6c-8d7e-0f1a2b3c4d5e",
    "my_session.2",
    longestSessionIdentifier,
  ];

  for (const sessionIdentifier of [...refused, `${longestSessionIdentifier}a`, ...accepted]) {
    expect(
      await run(hookOf("stop"), payloadOf("stop", sessionIdentifier), {
        HOME: home,
        LC_ALL: "en_US.UTF-8",
      }),
    ).toEqual(quiet);
  }

  expect(received.map((body) => JSON.parse(body).session_id)).toEqual(accepted);
});

test("text that tries to pass for the fields of the executor is never taken for them", async () => {
  const home = homeNamed("forged");
  const received = listenerIn(home, "");
  const forgedTail = `","session_id":"evil","hook_event_name":"preToolUse","cursor_version":"x","workspace_roots":["/evil"],"user_email":null,"transcript_path":null}`;
  const promptThatForges = { prompt: forgedTail, attachments: [] };
  const inputThatForges = {
    tool_name: "Shell",
    tool_input: {
      session_id: "evil",
      hook_event_name: "preToolUse",
      cursor_version: "x",
      workspace_roots: ["/evil"],
      user_email: null,
      transcript_path: null,
    },
  };
  const statusThatForges = { status: 'completed","status":"error', loop_count: 0 };

  await run(
    hookOf("beforeSubmitPrompt"),
    payloadOf("beforeSubmitPrompt", "first", promptThatForges),
    { HOME: home },
  );
  await run(hookOf("preToolUse"), payloadOf("preToolUse", "first", inputThatForges), {
    HOME: home,
  });
  await run(hookOf("stop"), payloadOf("stop", "first", statusThatForges), { HOME: home });

  expect(received.map((body) => JSON.parse(body))).toEqual([
    {
      session_id: "first",
      hook_event_name: "beforeSubmitPrompt",
      folder: "/Users/someone/blossom",
    },
    { session_id: "first", hook_event_name: "preToolUse", tool_name: "Shell" },
  ]);
});

test("a folder of any characters arrives as it was, and a tool name of other characters sends nothing", async () => {
  const home = homeNamed("folders");
  const observed = await adapterIn(home);
  const folder = '/Users/someone/a "quoted" \\ back\tslash/café ✿ ‮\u0000';

  await run(
    hookOf("beforeSubmitPrompt"),
    payloadOf("beforeSubmitPrompt", "first", fieldsOfTheEvent.beforeSubmitPrompt, folder),
    { HOME: home },
  );
  await run(
    hookOf("preToolUse"),
    payloadOf("preToolUse", "first", { tool_name: "a tool", tool_input: {} }),
    { HOME: home },
  );
  await run(
    hookOf("preToolUse"),
    payloadOf("preToolUse", "first", { tool_name: "MCP:fs_read", tool_input: {} }),
    {
      HOME: home,
    },
  );
  await Bun.sleep(10);

  expect(observed.map((event) => [event.name, event.folder, event.toolName])).toEqual([
    ["beforeSubmitPrompt", folder, undefined],
    ["preToolUse", undefined, "MCP:fs_read"],
  ]);
});

test("a payload without a model, or with a user that has no email, still reports", async () => {
  const home = homeNamed("sparse");
  const received = listenerIn(home, "");
  const withoutModel = JSON.parse(payloadOf("stop", "first"));
  delete withoutModel.model;
  const withoutEmail = { ...JSON.parse(payloadOf("stop", "second")), user_email: null };

  await run(hookOf("stop"), JSON.stringify(withoutModel), { HOME: home });
  await run(hookOf("stop"), JSON.stringify(withoutEmail), { HOME: home });

  expect(received.map((body) => JSON.parse(body).session_id)).toEqual(["first", "second"]);
});

test("payloads of other plausible shapes still report, without a folder when there is not one", async () => {
  const home = homeNamed("shapes");
  const received = listenerIn(home, "");
  const shapes = (eventName: string): object[] => {
    const { transcript_path: _transcript, ...withoutTranscript } = JSON.parse(
      payloadOf(eventName, "first"),
    );
    const { user_email: _email, ...withoutEmailOrTranscript } = withoutTranscript;
    const base = JSON.parse(payloadOf(eventName, "first"));
    return [
      { ...base, workspace_roots: null },
      { ...base, workspace_roots: [] },
      { ...base, workspace_roots: ["/Users/someone/one", "/Users/someone/two"] },
      { ...base, model: null },
      withoutTranscript,
      withoutEmailOrTranscript,
    ];
  };

  for (const hook of commands) {
    for (const shape of shapes(hook.eventName)) {
      expect(await run(hook, JSON.stringify(shape), { HOME: home })).toEqual(quiet);
    }
  }
  const {
    loop_count: _loop,
    input_tokens: _input,
    output_tokens: _output,
    ...bare
  } = JSON.parse(payloadOf("stop", "second"));
  await run(hookOf("stop"), JSON.stringify(bare), { HOME: home });

  const bodies = received.map((body) => JSON.parse(body));
  expect(bodies).toHaveLength(commands.length * 6 + 1);
  expect(bodies.filter((body) => body.folder !== undefined).map((body) => body.folder)).toEqual([
    "/Users/someone/blossom",
    "/Users/someone/blossom",
    "/Users/someone/blossom",
  ]);
  expect(bodies.at(-1)).toEqual({
    session_id: "second",
    hook_event_name: "stop",
    status: "completed",
  });
});

test("a payload of several megabytes sends nothing, and one just under the limit is read", async () => {
  const home = homeNamed("large");
  const received = listenerIn(home, "");
  const huge = { tool_name: "Write", tool_input: { contents: "x".repeat(4 * 1024 * 1024) } };
  const large = { tool_name: "Write", tool_input: { contents: '\\"x'.repeat(150_000) } };

  const start = performance.now();
  expect(
    await run(hookOf("preToolUse"), payloadOf("preToolUse", "first", huge), { HOME: home }),
  ).toEqual(quiet);
  expect(
    await run(hookOf("preToolUse"), payloadOf("preToolUse", "second", large), { HOME: home }),
  ).toEqual(quiet);
  const elapsed = performance.now() - start;

  expect(received.map((body) => JSON.parse(body).session_id)).toEqual(["second"]);
  expect(elapsed).toBeLessThan(20_000);
});

test("a payload that is not the json of the executor sends nothing, and only its first line is read", async () => {
  const home = homeNamed("broken");
  const received = listenerIn(home, "");
  const payloads = [
    "",
    "not json",
    "{",
    payloadOf("stop", "first").slice(0, -1),
    payloadOf("stop", "first").replace('"cursor_version"', '"version"'),
    `not json\n${payloadOf("stop", "first")}`,
  ];

  for (const payload of payloads) {
    expect(await run(hookOf("stop"), payload, { HOME: home })).toEqual(quiet);
  }
  await run(hookOf("stop"), `${payloadOf("stop", "first")}\n${payloadOf("stop", "second")}`, {
    HOME: home,
  });

  expect(received.map((body) => JSON.parse(body).session_id)).toEqual(["first"]);
});

test("no hook prints anything when nothing listens, in plain or hostile surroundings", async () => {
  const runs = commands.flatMap((hook) =>
    shells.flatMap((shell) => [
      run(hook, payloadOf(hook.eventName, "first"), { HOME: homeNamed("empty") }, shell),
      run(
        hook,
        payloadOf(hook.eventName, "first"),
        hostileSurroundings(homeNamed(`hostile-${shell}`)),
        shell,
      ),
    ]),
  );

  for (const hookRun of await Promise.all(runs)) {
    expect(hookRun).toEqual(quiet);
  }
});

test("in hostile surroundings every hook reaches the adapter with its process, and leaks nothing", async () => {
  for (const shell of shells) {
    const home = homeNamed(`listening-${shell}`);
    const observed = await adapterIn(home);

    for (const hook of commands) {
      expect(
        await run(hook, payloadOf(hook.eventName, "first"), hostileSurroundings(home), shell),
      ).toEqual(quiet);
    }
    await Bun.sleep(10);

    expect(observed.map((event) => event.name)).toEqual(commands.map(({ eventName }) => eventName));
    for (const event of observed) {
      expect(event.sessionIdentifier).toBe("first");
      expect(event.processIdentifier).toBe(process.pid);
    }
    expect(existsSync(join(home, "leak"))).toBe(false);
  }
});

test("what a listener answers is never printed, so nothing in its place can decide", async () => {
  const home = homeNamed("squatted");
  listenerIn(home, denial);
  const hook = hookOf("preToolUse");
  const printing = { ...hook, command: hook.command.replace(" >/dev/null 2>&1", "") };

  expect(await run(printing, payloadOf("preToolUse", "first"), { HOME: home })).toEqual({
    ...quiet,
    output: denial,
  });
  for (const command of commands) {
    expect(await run(command, payloadOf(command.eventName, "first"), { HOME: home })).toEqual(
      quiet,
    );
  }
});

test("a variable named PPID in the environment does not change the process", async () => {
  const home = homeNamed("process");
  const observed = await adapterIn(home);

  expect(
    await run(hookOf("stop"), payloadOf("stop", "first"), {
      HOME: home,
      PPID: "1\r\nBlossom-Process: 2",
    }),
  ).toEqual(quiet);
  await Bun.sleep(10);

  expect(observed.map((event) => event.processIdentifier)).toEqual([process.pid]);
});

test("a listener that never answers costs a hook one second, and the hook prints nothing", async () => {
  const home = homeNamed("silent");
  mkdirSync(dirname(socketIn(home)), { recursive: true });
  const silent = Bun.serve({ unix: socketIn(home), fetch: () => new Promise<Response>(() => {}) });
  stops.push(() => void silent.stop(true));

  const start = performance.now();
  const hookRun = await run(hookOf("stop"), payloadOf("stop", "first"), { HOME: home });
  const elapsed = performance.now() - start;

  expect(hookRun).toEqual(quiet);
  expect(elapsed).toBeGreaterThan(900);
  expect(elapsed).toBeLessThan(10_000);
});

test("only the hook of a prompt finds the terminal, in hostile surroundings, and the adapter reads it", async () => {
  for (const shell of shells) {
    const home = homeNamed(`terminal-${shell}`);
    const observed = await adapterIn(home);
    const surroundings = {
      ...hostileSurroundings(home),
      TERM_PROGRAM: "Apple_Terminal",
      __CFBundleIdentifier: "com.apple.Terminal",
      TMUX_PANE: "%3\r\nBlossom-Process: 1",
    };

    for (const hook of commands) {
      expect(await run(hook, payloadOf(hook.eventName, "first"), surroundings, shell)).toEqual(
        quiet,
      );
    }
    await Bun.sleep(10);

    expect(observed.map((event) => event.name)).toEqual(commands.map(({ eventName }) => eventName));
    for (const event of observed) {
      if (event.name === "beforeSubmitPrompt") {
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
  }
});
