import { afterEach, beforeEach, expect, spyOn, test } from "bun:test";
import { chmod, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { HookSessionTracker, SessionRefusal } from "@blossom/adapter";
import { OwnedSessions } from "../source/acting/sessions.ts";
import { claudeCodeAgent } from "../source/hook/agent.ts";
import { Clock } from "./clock.ts";
import { RecordingHost } from "./host.ts";

const fakeClaude = `
import { appendFileSync } from "node:fs";
import { createInterface } from "node:readline";

const record = process.env.FAKE_RECORD;
const mode = process.env.FAKE_MODE;
const note = (line) => appendFileSync(record, line + "\\n");
const write = (message) => process.stdout.write(JSON.stringify(message) + "\\n");
const session = process.argv.find((each) => each.startsWith("--session-id=") || each.startsWith("--resume="));
const sessionIdentifier = session?.slice(session.indexOf("=") + 1);
const waiting = new Map();
let working;

note("pid " + process.pid);
note("arguments " + JSON.stringify(process.argv.slice(2)));
note("folder " + process.cwd());
note("entrypoint " + (process.env.CLAUDE_CODE_ENTRYPOINT ?? "none"));

const result = (subtype) =>
  write({ type: "result", subtype, is_error: subtype !== "success", session_id: sessionIdentifier });
const toolUse = (identifier, command) =>
  write({
    type: "assistant",
    parent_tool_use_id: null,
    message: { content: [{ type: "tool_use", id: identifier, name: "Bash", input: { command, description: "Touch it" } }] },
  });
const ask = (identifier, input) =>
  new Promise((resolve) => {
    waiting.set("ask-" + identifier, resolve);
    write({
      type: "control_request",
      request_id: "ask-" + identifier,
      request: { subtype: "can_use_tool", tool_name: "Bash", input, permission_suggestions: [], tool_use_id: identifier },
    });
  });

async function turn() {
  write({ type: "system", subtype: "init", session_id: sessionIdentifier });
  if (mode === "quiet") {
    write({ type: "assistant", parent_tool_use_id: null, message: { content: [{ type: "text", text: "Done" }] } });
    result("success");
    return;
  }
  toolUse("call-1", "touch probe.txt");
  if (mode === "die") {
    process.exit(1);
  }
  if (mode === "long") {
    working = () => result("error_during_execution");
    return;
  }
  const input = { command: "touch probe.txt", description: "Touch it" };
  working = () => {
    write({ type: "control_cancel_request", request_id: "ask-call-1" });
    result("error_during_execution");
  };
  const answer = await ask("call-1", input);
  working = undefined;
  note("decided " + JSON.stringify(answer));
  const isAllowed = answer.behavior === "allow";
  write({
    type: "user",
    parent_tool_use_id: null,
    message: { content: [{ type: "tool_result", tool_use_id: "call-1", is_error: !isAllowed }] },
  });
  result("success");
}

createInterface({ input: process.stdin })
  .on("line", (line) => {
    const message = JSON.parse(line);
    if (message.type === "control_request") {
      note("control " + message.request.subtype);
      if (message.request.subtype === "initialize" && mode === "silent") {
        return;
      }
      write({ type: "control_response", response: { subtype: "success", request_id: message.request_id, response: {} } });
      if (message.request.subtype === "interrupt") {
        working?.();
        working = undefined;
      }
    } else if (message.type === "control_response") {
      waiting.get(message.response.request_id)?.(message.response.response);
    } else if (message.type === "user") {
      note("message " + JSON.stringify(message));
      void turn();
    }
  })
  .on("close", () => {
    note("input ended");
    setTimeout(() => process.exit(0), mode === "lingering" ? 60_000 : 10);
  });
`;

let folder: string;
let project: string;
let program: string;
let record: string;

beforeEach(async () => {
  folder = await mkdtemp(join(tmpdir(), "acting-"));
  project = join(folder, "project");
  program = join(folder, "claude");
  record = join(folder, "record");
  await mkdir(project);
  await writeFile(join(folder, "fake.mjs"), fakeClaude);
  await writeFile(
    program,
    `#!/bin/sh\nexec "${process.execPath}" "${join(folder, "fake.mjs")}" "$@"\n`,
  );
  await chmod(program, 0o755);
  await writeFile(record, "");
});

afterEach(async () => {
  await rm(folder, { recursive: true, force: true });
});

class Scene {
  readonly host = new RecordingHost();
  readonly observed = new Set<string>();
  readonly sessions: OwnedSessions;

  constructor(mode: string, mostRunning = 4, executable = program) {
    this.sessions = new OwnedSessions({
      program: executable,
      environment: {
        PATH: "/usr/bin:/bin",
        FAKE_RECORD: record,
        FAKE_MODE: mode,
        CLAUDE_CODE_ENTRYPOINT: "claude-vscode",
        CLAUDECODE: "1",
      },
      patienceInMilliseconds: 2_000,
      graceInMilliseconds: 300,
      mostRunning,
    });
    this.sessions.connect({
      tracker: new HookSessionTracker(
        this.host,
        claudeCodeAgent(this.host, "claude"),
        () => true,
        1_000,
        new Clock().runAfter,
      ),
      isObserved: (sessionIdentifier) => this.observed.has(sessionIdentifier),
    });
  }

  start(approval: "ask_before_commands" | "ask_before_edits" = "ask_before_edits") {
    return this.sessions.newSession({ agentId: "claude", cwd: project, approval });
  }

  prompt(sessionId: string, text: string, cancellation = new AbortController().signal) {
    return this.sessions.prompt({ sessionId, text }, cancellation);
  }

  async stop(sessionId: string, cancellation: AbortController): Promise<void> {
    cancellation.abort();
    await this.sessions.cancelTurn({ sessionId, isPromptAborted: true });
  }
}

async function recorded(): Promise<string[]> {
  return (await readFile(record, "utf8")).split("\n").filter((line) => line !== "");
}

async function sentMessages(): Promise<unknown[]> {
  return (await recorded())
    .filter((line) => line.startsWith("message "))
    .map((line) => JSON.parse(line.slice("message ".length)));
}

async function until(condition: () => boolean | Promise<boolean>): Promise<void> {
  for (let attempt = 0; attempt < 200; attempt += 1) {
    if (await condition()) {
      return;
    }
    await Bun.sleep(10);
  }
  throw new Error("the condition never held");
}

async function haveEnded(): Promise<boolean> {
  const identifiers = (await recorded())
    .filter((line) => line.startsWith("pid "))
    .map((line) => Number(line.slice("pid ".length)));
  return identifiers.every((identifier) => {
    try {
      process.kill(identifier, 0);
      return false;
    } catch {
      return true;
    }
  });
}

async function refusalOf(work: Promise<unknown>): Promise<string> {
  try {
    await work;
  } catch (thrown) {
    return thrown instanceof SessionRefusal ? thrown.reason : `error: ${String(thrown)}`;
  }
  return "nothing";
}

test("a new session starts claude without a shell, announces itself and names the folder", async () => {
  const scene = new Scene("quiet");

  const sessionId = await scene.start();

  expect(sessionId).toMatch(
    /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/,
  );
  expect(scene.host.calls).toEqual([`started ${sessionId} claude`]);
  expect(scene.host.titles).toEqual([`${sessionId} project undefined undefined`]);
  expect(await recorded()).toEqual([
    expect.stringMatching(/^pid \d+$/),
    `arguments ${JSON.stringify([
      "--print",
      "--verbose",
      "--input-format",
      "stream-json",
      "--output-format",
      "stream-json",
      "--permission-prompt-tool",
      "stdio",
      "--permission-mode",
      "default",
      "--setting-sources=user",
      `--session-id=${sessionId}`,
    ])}`,
    expect.stringMatching(/^folder .*\/project$/),
    "entrypoint none",
    "control initialize",
  ]);
  await scene.sessions.stop();
});

test("asking before commands only lets edits through without asking", async () => {
  const scene = new Scene("quiet");

  await scene.start("ask_before_commands");

  expect((await recorded())[1]).toContain('"--permission-mode","acceptEdits"');
  await scene.sessions.stop();
});

test("a prompt goes in on standard input and ends with the turn", async () => {
  const scene = new Scene("quiet");
  const sessionId = await scene.start();

  const stopReason = await scene.prompt(sessionId, "Explain the reducer\nand the tests");

  expect(stopReason).toBe("end_turn");
  expect(await sentMessages()).toEqual([
    {
      type: "user",
      session_id: sessionId,
      parent_tool_use_id: null,
      message: { role: "user", content: "Explain the reducer\nand the tests" },
    },
  ]);
  expect(scene.host.calls).toEqual([`started ${sessionId} claude`, `completed ${sessionId}`]);
  expect(scene.host.titles.at(-1)).toBe(`${sessionId} Explain the reducer undefined project`);
  await scene.sessions.stop();
});

test("a permission of a session Blossom started reaches the notch and its answer reaches claude", async () => {
  const scene = new Scene("work");
  const sessionId = await scene.start();

  const turn = scene.prompt(sessionId, "Touch a file");
  await until(() => scene.host.raised.length === 1);
  const raised = scene.host.raised[0];
  expect(raised?.sessionWasStarted).toBe(true);
  expect(raised?.request.toolCall.title).toBe("touch probe.txt");
  expect(raised?.request.toolCall.kind).toBe("execute");
  expect(raised?.request.options.map((option) => option.optionId)).toEqual(["allow", "reject"]);
  expect(scene.host.journal).toContain(`${sessionId} does "Touch it"`);
  scene.host.answer(0, { outcome: "selected", optionId: "allow" });

  expect(await turn).toBe("end_turn");
  expect(await recorded()).toContain(
    `decided ${JSON.stringify({
      behavior: "allow",
      updatedInput: { command: "touch probe.txt", description: "Touch it" },
    })}`,
  );
  expect(scene.host.work.at(-1)).toBe(`${sessionId} plans Touch it:completed`);
  await scene.sessions.stop();
});

test("a permission rejected in the notch is denied in claude", async () => {
  const scene = new Scene("work");
  const sessionId = await scene.start();

  const turn = scene.prompt(sessionId, "Touch a file");
  await until(() => scene.host.raised.length === 1);
  scene.host.answer(0, { outcome: "selected", optionId: "reject" });

  expect(await turn).toBe("end_turn");
  expect(await recorded()).toContain(
    `decided ${JSON.stringify({ behavior: "deny", message: "Rejected in Blossom." })}`,
  );
  expect(scene.host.work.at(-1)).toBe(`${sessionId} plans Touch it:failed`);
  await scene.sessions.stop();
});

test("a prompt in flight when the adapter stops is interrupted and answers cancelled", async () => {
  const scene = new Scene("long");
  const sessionId = await scene.start();

  const turn = scene.prompt(sessionId, "Count slowly");
  await until(async () => (await recorded()).some((line) => line.startsWith("message ")));
  await scene.sessions.stop();

  expect(await turn).toBe("cancelled");
  const lines = await recorded();
  expect(lines.indexOf("control interrupt")).toBeLessThan(lines.indexOf("input ended"));
  expect(scene.host.calls.at(-1)).toBe(`closed ${sessionId}`);
  await until(haveEnded);
});

test("a session another process holds is refused as held, and one nobody knows as unknown", async () => {
  const scene = new Scene("quiet");
  scene.observed.add("terminal-session");

  expect(await refusalOf(scene.prompt("terminal-session", "hi"))).toBe("held");
  expect(await refusalOf(scene.prompt("nobody", "hi"))).toBe("unknown");
  expect(await refusalOf(scene.sessions.closeSession("terminal-session"))).toBe("unknown");
  expect(await recorded()).toEqual([]);
});

test("a prompt that claude would run as a command is refused and never sent", async () => {
  const scene = new Scene("quiet");
  const sessionId = await scene.start();

  for (const text of ["/clear", "!rm -rf build", "  /compact", "\n/model opus"]) {
    expect(await refusalOf(scene.prompt(sessionId, text))).toBe("unable");
  }

  expect(await sentMessages()).toEqual([]);
  await scene.sessions.stop();
});

test("prompts that look like options, break lines or fill 64 KiB arrive whole and never as arguments", async () => {
  const scene = new Scene("quiet");
  const sessionId = await scene.start();
  const prompts = [
    "--help",
    "-p",
    "--dangerously-skip-permissions",
    "a\nb\r\nc",
    "x".repeat(65_536),
  ];

  for (const text of prompts) {
    expect(await scene.prompt(sessionId, text)).toBe("end_turn");
  }

  const sent = (await sentMessages()) as { message: { content: string } }[];
  expect(sent.map((message) => message.message.content)).toEqual(prompts);
  const startedWith = (await recorded()).filter((line) => line.startsWith("arguments "));
  expect(startedWith).toHaveLength(1);
  expect(startedWith[0]).not.toContain("help");
  await scene.sessions.stop();
});

test("a claude that dies during a turn fails it, and the next prompt resumes the session", async () => {
  const scene = new Scene("die");
  const sessionId = await scene.start();

  const failure = await refusalOf(scene.prompt(sessionId, "Touch a file\nSECRET-LINE"));

  expect(failure).toBe("error: Error: Claude Code ended during the turn");
  expect(scene.host.calls.at(-1)).toBe(`failed ${sessionId}`);
  await refusalOf(scene.prompt(sessionId, "Try again"));
  const startedWith = (await recorded()).filter((line) => line.startsWith("arguments "));
  expect(startedWith).toHaveLength(2);
  expect(startedWith[1]).toContain(`"--resume=${sessionId}"`);
  expect(startedWith[1]).not.toContain("--session-id");
  await scene.sessions.stop();
});

test("closing a session Blossom started ends its claude and closes it", async () => {
  const scene = new Scene("lingering");
  const sessionId = await scene.start();

  await scene.sessions.closeSession(sessionId);

  expect(scene.host.calls.at(-1)).toBe(`closed ${sessionId}`);
  expect(await haveEnded()).toBe(true);
  expect(await refusalOf(scene.prompt(sessionId, "hi"))).toBe("unknown");
});

test("stopping ends every claude Blossom started, even one that would linger", async () => {
  const scene = new Scene("lingering");
  const first = await scene.start();
  const second = await scene.start();

  await scene.sessions.stop();

  expect(await haveEnded()).toBe(true);
  expect(scene.host.calls.filter((call) => call.startsWith("closed"))).toEqual([
    `closed ${first}`,
    `closed ${second}`,
  ]);
});

test("no more sessions than allowed run at once", async () => {
  const scene = new Scene("quiet", 1);
  await scene.start();

  expect(await refusalOf(scene.start())).toStartWith("error:");
  expect((await recorded()).filter((line) => line.startsWith("arguments "))).toHaveLength(1);
  await scene.sessions.stop();
});

test("a claude that cannot start or does not answer announces nothing", async () => {
  const missing = new Scene("quiet", 4, join(folder, "missing"));
  expect(await refusalOf(missing.start())).toBe("error: Error: Claude Code did not start");

  const silent = new Scene("silent");
  expect(await refusalOf(silent.start())).toBe("error: Error: Claude Code did not start");

  expect([...missing.host.calls, ...silent.host.calls]).toEqual([]);
  await until(haveEnded);
});

test("what is typed never reaches standard error, the host's words or an error", async () => {
  const errors = spyOn(console, "error");
  const scene = new Scene("die");
  const sessionId = await scene.start();
  const secret = "SECRET-7f3a";

  const failure = await refusalOf(scene.prompt(sessionId, `Fix it\n${secret}`));
  await refusalOf(scene.prompt(sessionId, `/${secret}`));
  await scene.sessions.stop();

  const everything = [
    failure,
    ...scene.host.calls,
    ...scene.host.titles,
    ...scene.host.journal,
    ...scene.host.work,
    ...errors.mock.calls.flat().map(String),
  ].join("\n");
  expect(everything).not.toContain(secret);
  errors.mockRestore();
});

async function interrupts(): Promise<number> {
  return (await recorded()).filter((line) => line === "control interrupt").length;
}

test("stopping a turn of a session Blossom started interrupts it once and answers cancelled", async () => {
  const scene = new Scene("long");
  const sessionId = await scene.start();
  const cancellation = new AbortController();

  const turn = scene.prompt(sessionId, "Count slowly", cancellation.signal);
  await until(async () => (await sentMessages()).length === 1);
  await scene.stop(sessionId, cancellation);

  expect(await turn).toBe("cancelled");
  expect(await interrupts()).toBe(1);
  expect(scene.host.calls.at(-1)).toBe(`completed ${sessionId}`);
  await scene.sessions.stop();
  expect(await interrupts()).toBe(1);
});

test("a cancel of a turn no prompt of Blossom sent interrupts it once too", async () => {
  const scene = new Scene("long");
  const sessionId = await scene.start();

  const turn = scene.prompt(sessionId, "Count slowly");
  await until(async () => (await sentMessages()).length === 1);
  await scene.sessions.cancelTurn({ sessionId, isPromptAborted: false });
  await scene.sessions.cancelTurn({ sessionId, isPromptAborted: false });

  expect(await turn).toBe("cancelled");
  expect(await interrupts()).toBe(1);
  await scene.sessions.stop();
});

test("interrupting cancels the turn and leaves the next prompt running", async () => {
  const scene = new Scene("long");
  const sessionId = await scene.start();
  const cancellation = new AbortController();

  const first = scene.prompt(sessionId, "Count slowly", cancellation.signal);
  await until(async () => (await sentMessages()).length === 1);
  await scene.stop(sessionId, cancellation);
  expect(await first).toBe("cancelled");
  let hasEnded = false;
  const second = scene.prompt(sessionId, "Then count backwards").then((stopReason) => {
    hasEnded = true;
    return stopReason;
  });
  await until(async () => (await sentMessages()).length === 2);
  await Bun.sleep(100);

  expect(hasEnded).toBe(false);
  expect(scene.host.calls.at(-1)).toBe(`working ${sessionId}`);
  expect((await recorded()).filter((line) => line.startsWith("arguments "))).toHaveLength(1);
  await scene.sessions.stop();
  expect(await second).toBe("cancelled");
});

test("stopping a turn withdraws the permission it waits on and answers nothing for it", async () => {
  const scene = new Scene("work");
  const sessionId = await scene.start();
  const cancellation = new AbortController();

  const turn = scene.prompt(sessionId, "Touch a file", cancellation.signal);
  await until(() => scene.host.raised.length === 1);
  await scene.stop(sessionId, cancellation);

  expect(await turn).toBe("cancelled");
  expect(scene.host.withdrawn()).toEqual([true]);
  expect((await recorded()).some((line) => line.startsWith("decided "))).toBe(false);
  expect(await interrupts()).toBe(1);
  await scene.sessions.stop();
});

test("a cancel of a session Blossom did not start changes nothing", async () => {
  const scene = new Scene("quiet");
  scene.observed.add("terminal-session");

  await scene.sessions.cancelTurn({ sessionId: "terminal-session", isPromptAborted: false });

  expect(await recorded()).toEqual([]);
  expect(scene.host.calls).toEqual([]);
});
