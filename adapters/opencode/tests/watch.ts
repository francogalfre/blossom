import { afterAll, afterEach, expect, test } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { OpencodeSessions } from "../source/acting/sessions.ts";
import { watchService } from "../source/service/watch.ts";
import { SessionTracker } from "../source/session/tracker.ts";
import { envelope } from "./events.ts";
import { RecordingHost } from "./host.ts";

interface FakeService {
  port: number;
  requests: string[];
  send(event: object | string): void;
  end(): void;
  stop(): void;
}

const password = "the password of the service";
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

function fakeService(active: Record<string, object> = {}): FakeService {
  const encoder = new TextEncoder();
  const streams: ReadableStreamDefaultController<Uint8Array>[] = [];
  const requests: string[] = [];
  const server = Bun.serve({
    hostname: "127.0.0.1",
    port: 0,
    async fetch(request) {
      const url = new URL(request.url);
      if (request.headers.get("authorization") !== `Basic ${btoa(`opencode:${password}`)}`) {
        requests.push(`refused ${url.pathname}`);
        return new Response("", { status: 401 });
      }
      if (url.pathname === "/api/event") {
        requests.push(`subscribed ${url.searchParams.getAll("types").length}`);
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
        requests.push("listed the active sessions");
        return Response.json({ data: active });
      }
      if (request.method === "GET" && url.pathname.startsWith("/api/session/")) {
        requests.push(`described ${url.pathname}`);
        return Response.json({
          data: { id: "first", location: { directory: "/Users/someone/notch" } },
        });
      }
      requests.push(`${request.method} ${url.pathname} ${await request.text()}`);
      return new Response(null, { status: 204 });
    },
  });
  const port = server.port ?? 0;
  return {
    port,
    requests,
    send(event) {
      const text = typeof event === "string" ? event : `data: ${JSON.stringify(event)}\n\n`;
      for (const stream of streams) {
        stream.enqueue(encoder.encode(text));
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
}

function registrationFor(port: number, secret = password): string {
  const path = join(root, `service-${port}-${secret.length}.json`);
  writeFileSync(
    path,
    JSON.stringify({ url: `http://127.0.0.1:${port}`, pid: process.pid, password: secret }),
    {
      mode: 0o600,
    },
  );
  return path;
}

function watching(registrationPath: string): { host: RecordingHost; problems: string[] } {
  const host = new RecordingHost();
  const problems: string[] = [];
  const stopped = new AbortController();
  cleanups.push(() => stopped.abort());
  void watchService(
    {
      registrationPath,
      millisecondsBetweenAttempts: 20,
      track: (client) => new SessionTracker(host, "opencode", client),
      sessions: new OpencodeSessions(),
      report: (problem) => problems.push(problem),
    },
    stopped.signal,
  );
  return { host, problems };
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

test("events of the service reach Blossom, and an answer reaches the service", async () => {
  const service = fakeService();
  cleanups.push(service.stop);
  const { host } = watching(registrationFor(service.port));
  await until(() => service.requests.includes("subscribed 14"));

  service.send(envelope("session.execution.started", { sessionID: "first" }));
  service.send(
    envelope("permission.asked", {
      id: "per_1",
      sessionID: "first",
      action: "edit",
      resources: ["a.ts"],
    }),
  );
  await until(() => host.permissions.length === 1);
  host.permissions[0]?.answer({ outcome: "selected", optionId: "allow" });
  await until(() => service.requests.some((request) => request.startsWith("POST")));

  expect(host.calls).toEqual(["started first opencode", "requested first edit a.ts"]);
  expect(host.work).toEqual(["first titled notch"]);
  expect(service.requests).toEqual([
    "subscribed 14",
    "listed the active sessions",
    "described /api/session/first",
    'POST /api/session/first/permission/per_1/reply {"decision":"once"}',
  ]);
});

test("broken, unknown and split events change nothing and the stream goes on", async () => {
  const service = fakeService();
  cleanups.push(service.stop);
  const { host } = watching(registrationFor(service.port));
  await until(() => service.requests.includes("subscribed 14"));

  service.send("data: {not json\n\n");
  service.send(envelope("session.text.delta", { sessionID: "first", delta: "secret" }));
  service.send('data: {"type":"session.execution.started",');
  service.send('"data":{"sessionID":"first"}}\n\n');
  await until(() => host.calls.length === 1);

  expect(host.calls).toEqual(["started first opencode"]);
});

test("when the stream ends every session closes, and the adapter connects again", async () => {
  const service = fakeService();
  cleanups.push(service.stop);
  const { host } = watching(registrationFor(service.port));
  await until(() => service.requests.includes("subscribed 14"));

  service.send(envelope("session.execution.started", { sessionID: "first" }));
  await until(() => host.calls.length === 1);
  service.end();
  await until(() => host.calls.includes("closed first"));
  await until(() => service.requests.filter((request) => request === "subscribed 14").length === 2);
  service.send(envelope("session.execution.started", { sessionID: "first" }));
  await until(() => host.calls.length === 3);

  expect(host.calls).toEqual(["started first opencode", "closed first", "started first opencode"]);
});

test("a wrong password gets nothing, and the problem is reported once", async () => {
  const service = fakeService();
  cleanups.push(service.stop);
  const { host, problems } = watching(registrationFor(service.port, "a wrong password"));

  await until(() => service.requests.length >= 3);

  expect(host.calls).toEqual([]);
  expect(problems).toHaveLength(1);
  expect(problems[0]).toContain("401");
  expect(problems[0]).not.toContain("a wrong password");
});

test("with no registration, or one whose service is gone, nothing happens and nothing breaks", async () => {
  const gone = fakeService();
  const port = gone.port;
  gone.stop();
  const missing = watching(join(root, "missing.json"));
  const stale = watching(registrationFor(port));

  await Bun.sleep(200);

  expect(missing.host.calls).toEqual([]);
  expect(missing.problems).toEqual([]);
  expect(stale.host.calls).toEqual([]);
  expect(stale.problems).toHaveLength(1);
});

test("sessions that already work when the adapter connects show at once", async () => {
  const service = fakeService({ first: { status: "running" }, "../evil": {} });
  cleanups.push(service.stop);
  const { host } = watching(registrationFor(service.port));

  await until(() => host.calls.length === 1);

  expect(host.calls).toEqual(["started first opencode"]);
});

test("a service that never answers is given up on and tried again", async () => {
  const listener = Bun.listen({
    hostname: "127.0.0.1",
    port: 0,
    socket: { data() {} },
  });
  cleanups.push(() => listener.stop(true));
  const { host, problems } = watching(registrationFor(listener.port));

  await until(() => problems.length === 1);

  expect(host.calls).toEqual([]);
  expect(problems[0]).not.toContain(password);
});
