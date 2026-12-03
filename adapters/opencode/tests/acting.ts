import { afterAll, afterEach, expect, spyOn, test } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { SessionRefusal } from "@blossom/adapter";
import { OpencodeSessions } from "../source/acting/sessions.ts";
import { watchService } from "../source/service/watch.ts";
import { SessionTracker } from "../source/session/tracker.ts";
import { envelope } from "./events.ts";
import { RecordingHost } from "./host.ts";

interface FakeService {
  port: number;
  requests: string[];
  createdCount: number;
  hasListedActiveSessions: boolean;
  promptStatus: number;
  millisecondsBeforeAnswering: number;
  onPrompt: (sessionIdentifier: string) => void;
  send(type: string, data: object): void;
  end(): void;
  stop(): void;
}

interface Scene {
  service: FakeService;
  host: RecordingHost;
  sessions: OpencodeSessions;
  problems: string[];
}

const password = "the password of the service";
const secret = "Rotate the key sk-live-4242 and tell nobody";
const folder = "/Users/someone/blossom";
const rulesOfTheAgent = [
  { action: "*", resource: "*", effect: "allow" },
  { action: "shell", resource: "git push*", effect: "deny" },
  { action: "shell", resource: "git status", effect: "allow" },
  { action: "edit", resource: "*.lock", effect: "deny" },
];
const root = mkdtempSync("/tmp/blossom");
const cleanups: (() => void)[] = [];

afterEach(() => {
  for (const cleanup of cleanups.splice(0)) {
    cleanup();
  }
});

afterAll(() => {
  rmSync(root, { recursive: true });
});

function fakeService(): FakeService {
  const encoder = new TextEncoder();
  const streams: ReadableStreamDefaultController<Uint8Array>[] = [];
  const fake: FakeService = {
    port: 0,
    requests: [],
    createdCount: 0,
    hasListedActiveSessions: false,
    promptStatus: 200,
    millisecondsBeforeAnswering: 0,
    onPrompt: () => undefined,
    send(type, data) {
      for (const stream of streams) {
        stream.enqueue(encoder.encode(`data: ${JSON.stringify(envelope(type, data))}\n\n`));
      }
    },
    end() {
      for (const stream of streams.splice(0)) {
        stream.close();
      }
    },
    stop() {
      void server.stop(true);
    },
  };
  const server = Bun.serve({
    hostname: "127.0.0.1",
    port: 0,
    async fetch(request) {
      const url = new URL(request.url);
      if (request.headers.get("authorization") !== `Basic ${btoa(`opencode:${password}`)}`) {
        return new Response("", { status: 401 });
      }
      if (url.pathname === "/api/event") {
        return new Response(
          new ReadableStream<Uint8Array>({
            start(controller) {
              streams.push(controller);
              controller.enqueue(encoder.encode('data: {"type":"server.connected","data":{}}\n\n'));
            },
          }),
          { headers: { "content-type": "text/event-stream" } },
        );
      }
      if (url.pathname === "/api/session/active") {
        fake.hasListedActiveSessions = true;
        return Response.json({ data: {} });
      }
      const body = request.method === "GET" ? "" : await request.text();
      fake.requests.push(
        `${request.method} ${url.pathname}${decodeURIComponent(url.search)} ${body}`.trimEnd(),
      );
      await Bun.sleep(fake.millisecondsBeforeAnswering);
      return answer(fake, request.method, url.pathname, body);
    },
  });
  fake.port = server.port ?? 0;
  return fake;
}

function answer(fake: FakeService, method: string, path: string, body: string): Response {
  const [, , , sessionIdentifier, action] = path.split("/");
  if (method === "GET" && path === "/api/agent") {
    return Response.json({
      location: { directory: folder },
      data: [
        { id: "explore", mode: "subagent", hidden: false, permissions: [] },
        { id: "build", mode: "primary", hidden: false, permissions: rulesOfTheAgent },
      ],
    });
  }
  if (method === "POST" && path === "/api/session") {
    fake.createdCount += 1;
    const createdIdentifier = `ses_${fake.createdCount}`;
    const { location } = JSON.parse(body) as { location: { directory: string } };
    fake.send("session.created", { sessionID: createdIdentifier, location });
    return Response.json({ data: { id: createdIdentifier, location } });
  }
  if (method === "GET" && sessionIdentifier !== undefined && action === undefined) {
    return Response.json({ data: { id: sessionIdentifier, location: { directory: folder } } });
  }
  if (method === "POST" && action === "prompt" && sessionIdentifier !== undefined) {
    if (fake.promptStatus === 200) {
      queueMicrotask(() => fake.onPrompt(sessionIdentifier));
    }
    return Response.json({ data: { id: "msg_1" } }, { status: fake.promptStatus });
  }
  if (method === "POST" && action === "interrupt" && sessionIdentifier !== undefined) {
    fake.send("session.execution.interrupted", { sessionID: sessionIdentifier, reason: "user" });
    return Response.json({ interrupted: true });
  }
  return new Response(null, { status: 204 });
}

function registrationFor(port: number): string {
  const path = join(root, `service-${port}.json`);
  writeFileSync(
    path,
    JSON.stringify({ url: `http://127.0.0.1:${port}`, pid: process.pid, password }),
    { mode: 0o600 },
  );
  return path;
}

function watching(registrationPath: string, service: FakeService): Scene {
  const host = new RecordingHost();
  const sessions = new OpencodeSessions();
  const problems: string[] = [];
  const stopped = new AbortController();
  cleanups.push(() => stopped.abort());
  void watchService(
    {
      registrationPath,
      millisecondsBetweenAttempts: 20,
      track: (client) => new SessionTracker(host, "opencode", client),
      sessions,
      report: (problem) => problems.push(problem),
    },
    stopped.signal,
  );
  return { service, host, sessions, problems };
}

async function connected(): Promise<Scene> {
  const service = fakeService();
  cleanups.push(service.stop);
  const scene = watching(registrationFor(service.port), service);
  await until(() => service.hasListedActiveSessions);
  return scene;
}

function finishing(service: FakeService, stage: "succeeded" | "failed" = "succeeded"): void {
  service.onPrompt = (sessionIdentifier) => {
    service.send("session.execution.started", { sessionID: sessionIdentifier });
    service.send(`session.execution.${stage}`, { sessionID: sessionIdentifier });
  };
}

function working(service: FakeService): void {
  service.onPrompt = (sessionIdentifier) => {
    service.send("session.execution.started", { sessionID: sessionIdentifier });
  };
}

async function failureOf(promise: Promise<unknown>): Promise<Error> {
  try {
    await promise;
  } catch (error) {
    if (error instanceof Error) {
      return error;
    }
  }
  throw new Error("the promise did not fail");
}

async function until(holds: () => boolean): Promise<void> {
  const deadline = Date.now() + 10_000;
  while (!holds()) {
    if (Date.now() > deadline) {
      throw new Error("the condition never held");
    }
    await Bun.sleep(5);
  }
}

const neverCancelled = new AbortController().signal;

test("a new session is created in the folder with rules that ask, and announced before the answer", async () => {
  const { service, host, sessions } = await connected();

  const sessionIdentifier = await sessions.newSession({
    agentId: "opencode",
    cwd: folder,
    approval: "ask_before_commands",
  });

  expect(sessionIdentifier).toBe("ses_1");
  expect(host.calls).toEqual(["started ses_1 opencode"]);
  expect(host.work).toEqual(["ses_1 titled blossom"]);
  expect(service.requests).toEqual([
    `GET /api/agent?location[directory]=${folder}`,
    `POST /api/session ${JSON.stringify({
      location: { directory: folder },
      permissions: [
        { action: "shell", resource: "*", effect: "ask" },
        { action: "shell", resource: "*", effect: "ask" },
        { action: "shell", resource: "git push*", effect: "deny" },
        { action: "shell", resource: "git status", effect: "ask" },
      ],
    })}`,
  ]);
});

test("a session that asks before edits asks before every edit too, and keeps what the agent denies", async () => {
  const { service, sessions } = await connected();

  await sessions.newSession({ agentId: "opencode", cwd: folder, approval: "ask_before_edits" });

  const created = service.requests.find((request) => request.startsWith("POST /api/session"));
  expect(created).toContain(
    JSON.stringify([
      { action: "edit", resource: "*", effect: "ask" },
      { action: "edit", resource: "*", effect: "ask" },
      { action: "edit", resource: "*.lock", effect: "deny" },
    ]).slice(1, -1),
  );
});

test("a prompt is sent as it was typed and answered when the turn ends", async () => {
  const { service, host, sessions } = await connected();
  const sessionIdentifier = await sessions.newSession({
    agentId: "opencode",
    cwd: folder,
    approval: "ask_before_commands",
  });
  finishing(service);

  const stopReason = await sessions.prompt(
    { sessionId: sessionIdentifier, text: secret },
    neverCancelled,
  );

  expect(stopReason).toBe("end_turn");
  expect(service.requests.at(-1)).toBe(
    `POST /api/session/ses_1/prompt ${JSON.stringify({ text: secret })}`,
  );
  expect(host.calls).toEqual(["started ses_1 opencode", "completed ses_1"]);
});

test("a failed turn ends the prompt too, and the session reports the failure", async () => {
  const { service, host, sessions } = await connected();
  await sessions.newSession({ agentId: "opencode", cwd: folder, approval: "ask_before_commands" });
  finishing(service, "failed");

  expect(await sessions.prompt({ sessionId: "ses_1", text: secret }, neverCancelled)).toBe(
    "end_turn",
  );
  expect(host.calls.at(-1)).toBe("failed ses_1");
});

test("a cancellation interrupts the turn and answers cancelled", async () => {
  const { service, sessions } = await connected();
  await sessions.newSession({ agentId: "opencode", cwd: folder, approval: "ask_before_commands" });
  working(service);
  const cancellation = new AbortController();

  const answered = sessions.prompt({ sessionId: "ses_1", text: secret }, cancellation.signal);
  await until(() => service.requests.some((request) => request.includes("/prompt")));
  cancellation.abort();

  expect(await answered).toBe("cancelled");
  expect(service.requests.at(-1)).toBe("POST /api/session/ses_1/interrupt");
});

test("a cancel interrupts a turn the user started in OpenCode, with no prompt of Blossom in flight", async () => {
  const { service, host, sessions } = await connected();
  service.send("session.execution.started", { sessionID: "ses_terminal" });
  await until(() => host.calls.includes("started ses_terminal opencode"));

  await sessions.cancelTurn({ sessionId: "ses_terminal", isPromptAborted: false });

  expect(service.requests.at(-1)).toBe("POST /api/session/ses_terminal/interrupt");
});

test("a cancel of a prompt in flight interrupts its turn once", async () => {
  const { service, sessions } = await connected();
  await sessions.newSession({ agentId: "opencode", cwd: folder, approval: "ask_before_commands" });
  working(service);
  const cancellation = new AbortController();

  const answered = sessions.prompt({ sessionId: "ses_1", text: secret }, cancellation.signal);
  await until(() => service.requests.some((request) => request.includes("/prompt")));
  cancellation.abort();
  await sessions.cancelTurn({ sessionId: "ses_1", isPromptAborted: true });

  expect(await answered).toBe("cancelled");
  expect(service.requests.filter((request) => request.endsWith("/interrupt"))).toEqual([
    "POST /api/session/ses_1/interrupt",
  ]);
});

test("a cancel of a session the adapter does not follow is refused as unknown and sends nothing", async () => {
  const { service, sessions } = await connected();

  const refusal = await failureOf(
    sessions.cancelTurn({ sessionId: "ses_404", isPromptAborted: false }),
  );

  expect((refusal as SessionRefusal).reason).toBe("unknown");
  expect(service.requests).toEqual([]);
});

test("stopping interrupts the sessions Blossom started and no other", async () => {
  const { service, host, sessions } = await connected();
  await sessions.newSession({ agentId: "opencode", cwd: folder, approval: "ask_before_commands" });
  await sessions.newSession({ agentId: "opencode", cwd: folder, approval: "ask_before_edits" });
  service.send("session.execution.started", { sessionID: "ses_terminal" });
  await until(() => host.calls.includes("started ses_terminal opencode"));

  await sessions.stop();

  expect(service.requests.filter((request) => request.endsWith("/interrupt")).toSorted()).toEqual([
    "POST /api/session/ses_1/interrupt",
    "POST /api/session/ses_2/interrupt",
  ]);
});

test("a prompt to a session the adapter does not know, or the service does not, is refused as unknown", async () => {
  const { service, sessions } = await connected();

  const notTracked = await failureOf(
    sessions.prompt({ sessionId: "ses_404", text: secret }, neverCancelled),
  );
  service.send("session.execution.started", { sessionID: "ses_gone" });
  service.send("session.execution.succeeded", { sessionID: "ses_gone" });
  await until(() => service.requests.includes("GET /api/session/ses_gone"));
  await Bun.sleep(20);
  service.promptStatus = 404;
  const goneFromTheService = await failureOf(
    sessions.prompt({ sessionId: "ses_gone", text: secret }, neverCancelled),
  );

  expect(notTracked).toBeInstanceOf(SessionRefusal);
  expect((notTracked as SessionRefusal).reason).toBe("unknown");
  expect(goneFromTheService).toBeInstanceOf(SessionRefusal);
  expect((goneFromTheService as SessionRefusal).reason).toBe("unknown");
  expect(service.requests.filter((request) => request.includes("/prompt"))).toHaveLength(1);
});

test("a session the user has open in OpenCode's terminal takes the prompt through the shared service", async () => {
  const { service, host, sessions } = await connected();
  service.send("session.execution.started", { sessionID: "ses_terminal" });
  service.send("session.execution.succeeded", { sessionID: "ses_terminal" });
  await until(() => host.calls.includes("completed ses_terminal"));
  finishing(service);

  const stopReason = await sessions.prompt(
    { sessionId: "ses_terminal", text: secret },
    neverCancelled,
  );

  expect(stopReason).toBe("end_turn");
  expect(service.requests).toContain(
    `POST /api/session/ses_terminal/prompt ${JSON.stringify({ text: secret })}`,
  );
});

test("closing interrupts and archives a session Blossom started, and never one it did not", async () => {
  const { service, host, sessions } = await connected();
  await sessions.newSession({ agentId: "opencode", cwd: folder, approval: "ask_before_commands" });
  service.send("session.execution.started", { sessionID: "ses_terminal" });
  await until(() => host.calls.includes("started ses_terminal opencode"));

  await sessions.closeSession("ses_1");
  const refusal = await failureOf(sessions.closeSession("ses_terminal"));

  expect(service.requests.slice(-2)).toEqual([
    "POST /api/session/ses_1/interrupt",
    `PATCH /api/session/ses_1 ${JSON.stringify({ archived: true })}`,
  ]);
  expect(host.calls).toContain("closed ses_1");
  expect(host.calls).not.toContain("closed ses_terminal");
  expect((refusal as SessionRefusal).reason).toBe("unknown");
});

test("a service that stops during a turn fails the prompt, and one that is not running starts nothing", async () => {
  const { service, sessions } = await connected();
  await sessions.newSession({ agentId: "opencode", cwd: folder, approval: "ask_before_commands" });
  working(service);

  const answered = sessions.prompt({ sessionId: "ses_1", text: secret }, neverCancelled);
  await until(() => service.requests.some((request) => request.includes("/prompt")));
  service.end();
  service.stop();
  const midTurn = await failureOf(answered);
  const notRunning = await failureOf(
    sessions.newSession({ agentId: "opencode", cwd: folder, approval: "ask_before_commands" }),
  );

  expect(midTurn.message).toContain("ended during the turn");
  expect(notRunning.message).toBe("OpenCode's service is not running");
  expect(notRunning).not.toBeInstanceOf(SessionRefusal);
});

test("a slow service is waited for, and a turn that ends before the prompt is answered still ends it", async () => {
  const { service, sessions } = await connected();
  service.millisecondsBeforeAnswering = 300;
  await sessions.newSession({ agentId: "opencode", cwd: folder, approval: "ask_before_commands" });
  finishing(service);

  expect(await sessions.prompt({ sessionId: "ses_1", text: secret }, neverCancelled)).toBe(
    "end_turn",
  );
});

test("the text of a prompt appears in no error, no report and nothing sent to Blossom", async () => {
  const written: string[] = [];
  const console = spyOn(globalThis.console, "error").mockImplementation((...values) => {
    written.push(values.map(String).join(" "));
  });
  cleanups.push(() => console.mockRestore());
  const { service, host, sessions, problems } = await connected();
  await sessions.newSession({ agentId: "opencode", cwd: folder, approval: "ask_before_commands" });
  const failures: Error[] = [];

  service.promptStatus = 500;
  failures.push(
    await failureOf(sessions.prompt({ sessionId: "ses_1", text: secret }, neverCancelled)),
  );
  service.promptStatus = 404;
  failures.push(
    await failureOf(sessions.prompt({ sessionId: "ses_1", text: secret }, neverCancelled)),
  );
  failures.push(
    await failureOf(sessions.prompt({ sessionId: "ses_9", text: secret }, neverCancelled)),
  );
  service.promptStatus = 200;
  working(service);
  const answered = sessions.prompt({ sessionId: "ses_1", text: secret }, neverCancelled);
  failures.push(
    await failureOf(sessions.prompt({ sessionId: "ses_1", text: secret }, neverCancelled)),
  );
  service.end();
  failures.push(await failureOf(answered));

  const everything = [
    ...failures.map((failure) => `${failure.message} ${String(failure)}`),
    ...problems,
    ...written,
    ...host.calls,
    ...host.work,
  ].join("\n");
  expect(failures).toHaveLength(5);
  expect(everything).not.toContain("sk-live-4242");
  expect(everything).not.toContain("Rotate the key");
});
