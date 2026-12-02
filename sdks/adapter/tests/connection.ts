import { describe, expect, test } from "bun:test";
import { Connection } from "../source/connection.ts";
import type { Message } from "../source/protocol/message.ts";
import type { PlanEntry } from "../source/protocol/session.ts";
import type { Clock } from "../source/system/clock.ts";
import type { StdioTransport } from "../source/transport/stdio.ts";

interface Waiting {
  due: number;
  callback: () => void;
}

class ManualClock implements Clock {
  #now = 0;
  readonly #waiting = new Set<Waiting>();

  now(): number {
    return this.#now;
  }

  runAfter(milliseconds: number, callback: () => void): () => void {
    const waiting = { due: this.#now + milliseconds, callback };
    this.#waiting.add(waiting);
    return () => {
      this.#waiting.delete(waiting);
    };
  }

  advance(milliseconds: number): void {
    this.#now += milliseconds;
    for (const waiting of this.#waiting) {
      if (waiting.due <= this.#now && this.#waiting.delete(waiting)) {
        waiting.callback();
      }
    }
  }
}

class RecordingTransport implements Pick<StdioTransport, "send" | "listen"> {
  readonly updates: unknown[] = [];

  send(message: Message): void {
    const params = message.params as { update?: unknown };
    this.updates.push(params.update ?? message.method);
  }

  listen(): Promise<void> {
    return Promise.resolve();
  }
}

function connected(): {
  connection: Connection;
  transport: RecordingTransport;
  clock: ManualClock;
} {
  const transport = new RecordingTransport();
  const clock = new ManualClock();
  return { connection: new Connection(transport, clock), transport, clock };
}

function output(text: string): unknown {
  return { sessionUpdate: "output_update", text };
}

describe("a name", () => {
  test("carries its branch and its project next to the title", () => {
    const { connection, transport } = connected();

    connection.nameSession("run", "ci", "main", "blossom");

    expect(transport.updates).toEqual([
      { sessionUpdate: "session_info_update", title: "ci", branch: "main", project: "blossom" },
    ]);
  });
});

describe("output", () => {
  test("is sent at most four times a second, joining what was printed in between", () => {
    const { connection, transport, clock } = connected();

    connection.reportOutput("first", "one\n");
    connection.reportOutput("first", "two\n");
    connection.reportOutput("first", "three\n");
    clock.advance(249);
    expect(transport.updates).toEqual([output("one\n")]);

    clock.advance(1);
    expect(transport.updates).toEqual([output("one\n"), output("two\nthree\n")]);

    clock.advance(250);
    connection.reportOutput("first", "four\n");
    expect(transport.updates).toEqual([output("one\n"), output("two\nthree\n"), output("four\n")]);
  });

  test("of one session does not hold back another", () => {
    const { connection, transport } = connected();

    connection.reportOutput("first", "a");
    connection.reportOutput("second", "b");

    expect(transport.updates).toEqual([output("a"), output("b")]);
  });

  test("held back is sent before a status, so none of it lands in the next turn", () => {
    const { connection, transport, clock } = connected();

    connection.reportOutput("first", "one\n");
    connection.reportOutput("first", "two\n");
    connection.updateSession("first", "completed");
    clock.advance(1_000);

    expect(transport.updates).toEqual([
      output("one\n"),
      output("two\n"),
      { sessionUpdate: "status_update", status: "completed" },
    ]);
  });

  test("held back is dropped when its session closes", () => {
    const { connection, transport, clock } = connected();

    connection.reportOutput("first", "one\n");
    connection.reportOutput("first", "two\n");
    connection.closeSession("first");
    clock.advance(1_000);

    expect(transport.updates).toEqual([output("one\n"), "session/closed"]);
  });

  test("far above the limit keeps its end and stays above it, so the host marks it cut", () => {
    const { connection, transport } = connected();

    connection.reportOutput("first", `${"x".repeat(200 * 1024)}end`);

    const [update] = transport.updates as { text: string }[];
    expect(update?.text.length).toBe(64 * 1024 + 1);
    expect(update?.text.endsWith("end")).toBe(true);
  });

  test("that is empty sends nothing", () => {
    const { connection, transport } = connected();

    connection.reportOutput("first", "");

    expect(transport.updates).toEqual([]);
  });
});

describe("plan", () => {
  const entries: PlanEntry[] = [{ content: "Read", status: "in_progress" }];

  test("is sent only when it differs from the last one of the turn", () => {
    const { connection, transport } = connected();

    connection.reportPlan("first", entries);
    connection.reportPlan("first", [{ content: "Read", status: "in_progress" }]);
    connection.reportPlan("first", [{ content: "Read", status: "completed" }]);

    expect(transport.updates).toEqual([
      { sessionUpdate: "plan", entries },
      { sessionUpdate: "plan", entries: [{ content: "Read", status: "completed" }] },
    ]);
  });

  test("is sent again after a status, which may start a new turn", () => {
    const { connection, transport } = connected();

    connection.reportPlan("first", entries);
    connection.updateSession("first", "working");
    connection.reportPlan("first", entries);

    expect(transport.updates).toEqual([
      { sessionUpdate: "plan", entries },
      { sessionUpdate: "status_update", status: "working" },
      { sessionUpdate: "plan", entries },
    ]);
  });

  test("keeps its last fifty entries that have something to draw", () => {
    const { connection, transport } = connected();
    const many: PlanEntry[] = Array.from({ length: 80 }, (_, index) => ({
      content: index % 2 === 0 ? `step ${index}` : " ",
      status: "pending",
    }));

    connection.reportPlan("first", many);

    const [update] = transport.updates as { entries: PlanEntry[] }[];
    expect(update?.entries.length).toBe(40);
    expect(update?.entries[0]?.content).toBe("step 0");
  });
});

describe("context", () => {
  test("keeps its first four labels that have something to draw", () => {
    const { connection, transport } = connected();

    connection.reportContext("first", ["blossom", " ", "main", "a", "b", "c"]);

    expect(transport.updates).toEqual([
      { sessionUpdate: "context_update", context: ["blossom", "main", "a", "b"] },
    ]);
  });
});

class MessageTransport implements Pick<StdioTransport, "send" | "listen"> {
  readonly messages: Message[] = [];

  send(message: Message): void {
    this.messages.push(message);
  }

  listen(): Promise<void> {
    return Promise.resolve();
  }
}

describe("a question", () => {
  const question = {
    sessionId: "first",
    question: "Which database should I use?",
    options: [
      { optionId: "postgres", name: "Postgres" },
      { optionId: "sqlite", name: "SQLite" },
    ],
  };

  test("is asked as a form with one choice, after the agent client protocol", () => {
    const transport = new MessageTransport();
    const connection = new Connection(transport);

    void connection.askQuestion(question);

    expect(transport.messages).toEqual([
      {
        jsonrpc: "2.0",
        id: 1,
        method: "elicitation/create",
        params: {
          sessionId: "first",
          mode: "form",
          message: "Which database should I use?",
          requestedSchema: {
            type: "object",
            properties: {
              answer: {
                type: "string",
                oneOf: [
                  { const: "postgres", title: "Postgres" },
                  { const: "sqlite", title: "SQLite" },
                ],
              },
            },
            required: ["answer"],
          },
        },
      },
    ]);
  });

  test("resolves with the option chosen, and with cancelled for anything else", async () => {
    const connection = new Connection(new MessageTransport());

    const answered = connection.askQuestion(question);
    const cancelled = connection.askQuestion(question);
    const unreadable = connection.askQuestion(question);
    connection.resolve(1, { action: "accept", content: { answer: "sqlite" } });
    connection.resolve(2, { action: "cancel" });
    connection.resolve(3, { action: "accept", content: { other: "sqlite" } });

    expect(await answered).toEqual({ outcome: "selected", optionId: "sqlite" });
    expect(await cancelled).toEqual({ outcome: "cancelled" });
    expect(await unreadable).toEqual({ outcome: "cancelled" });
  });

  test("is withdrawn like a permission when its signal aborts", async () => {
    const transport = new MessageTransport();
    const connection = new Connection(transport);
    const withdrawal = new AbortController();

    const outcome = connection.askQuestion(question, withdrawal.signal);
    withdrawal.abort();
    connection.resolve(1, { action: "cancel" });

    expect(transport.messages[1]).toEqual({
      jsonrpc: "2.0",
      method: "$/cancel_request",
      params: { requestId: 1 },
    });
    expect(await outcome).toEqual({ outcome: "cancelled" });
  });
});
