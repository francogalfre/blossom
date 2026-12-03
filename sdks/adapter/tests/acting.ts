import { describe, expect, test } from "bun:test";
import { Dispatcher } from "../source/acting/dispatcher.ts";
import { SessionRefusal } from "../source/acting/refusal.ts";
import type { Prompt, Sessions, TurnCancellation } from "../source/acting/sessions.ts";
import type { StopReason } from "../source/protocol/acting.ts";
import type { Message } from "../source/protocol/message.ts";

class RecordingTransport {
  readonly sent: Message[] = [];

  send(message: Message): void {
    this.sent.push(message);
  }
}

function dispatching(sessions: Sessions): {
  dispatcher: Dispatcher;
  sent: Message[];
  reported: string[];
} {
  const transport = new RecordingTransport();
  const reported: string[] = [];
  const report = (problem: string): void => {
    reported.push(problem);
  };
  return {
    dispatcher: new Dispatcher(transport, sessions, report),
    sent: transport.sent,
    reported,
  };
}

function request(id: number, method: string, params: unknown): Message {
  return { jsonrpc: "2.0", id, method, params };
}

function prompt(id: number, sessionId: string, text: string): Message {
  return request(id, "session/prompt", { sessionId, prompt: [{ type: "text", text }] });
}

function cancel(sessionId: string): Message {
  return { jsonrpc: "2.0", method: "session/cancel", params: { sessionId } };
}

describe("a new session", () => {
  test("answers with the identifier the adapter gave it", async () => {
    const { dispatcher, sent } = dispatching({
      newSession: (session) => Promise.resolve(`${session.agentId}-${session.approval}`),
    });

    await dispatcher.receive(
      request(1, "session/new", {
        agentId: "aurora",
        cwd: "/Users/you/blossom",
        approval: "ask_before_edits",
      }),
    );

    expect(sent).toEqual([
      { jsonrpc: "2.0", id: 1, result: { sessionId: "aurora-ask_before_edits" } },
    ]);
  });

  test("is refused as a method the adapter does not have when it starts none", async () => {
    const { dispatcher, sent } = dispatching({});

    await dispatcher.receive(request(1, "session/new", { agentId: "aurora" }));

    expect(sent[0]?.error?.code).toBe(-32601);
  });
});

describe("a prompt", () => {
  test("reaches the adapter as text and answers how the turn ended", async () => {
    const prompts: Prompt[] = [];
    const { dispatcher, sent } = dispatching({
      prompt: (received) => {
        prompts.push(received);
        return Promise.resolve("end_turn");
      },
    });

    await dispatcher.receive(prompt(2, "aurora-1", "Run the tests"));

    expect(prompts).toEqual([{ sessionId: "aurora-1", text: "Run the tests" }]);
    expect(sent).toEqual([{ jsonrpc: "2.0", id: 2, result: { stopReason: "end_turn" } }]);
  });

  test("is cancelled through its signal by a cancellation of its session", async () => {
    const { dispatcher, sent } = dispatching({
      prompt: (_, cancellation) =>
        new Promise<StopReason>((resolve) => {
          cancellation.addEventListener("abort", () => resolve("cancelled"));
        }),
    });

    const answered = dispatcher.receive(prompt(3, "aurora-1", "Keep going"));
    await dispatcher.receive(cancel("another"));
    expect(sent).toEqual([]);

    await dispatcher.receive(cancel("aurora-1"));
    await answered;

    expect(sent).toEqual([{ jsonrpc: "2.0", id: 3, result: { stopReason: "cancelled" } }]);
  });

  test("refused by the adapter answers with the code of its reason", async () => {
    const { dispatcher, sent } = dispatching({
      prompt: (received) =>
        received.sessionId === "held"
          ? Promise.reject(new SessionRefusal("held", "The terminal holds it"))
          : Promise.reject(new Error("broken")),
    });

    await dispatcher.receive(prompt(4, "held", "Run the tests"));
    await dispatcher.receive(prompt(5, "other", "Run the tests"));

    expect(sent).toEqual([
      { jsonrpc: "2.0", id: 4, error: { code: -32010, message: "The terminal holds it" } },
      { jsonrpc: "2.0", id: 5, error: { code: -32603, message: "Error: broken" } },
    ]);
  });
});

describe("cancelling a turn", () => {
  test("reaches the adapter for a session with no prompt of blossom in flight", async () => {
    const cancelled: TurnCancellation[] = [];
    const { dispatcher, sent } = dispatching({
      cancelTurn: (cancellation) => {
        cancelled.push(cancellation);
        return Promise.resolve();
      },
    });

    await dispatcher.receive(cancel("aurora-terminal"));

    expect(cancelled).toEqual([{ sessionId: "aurora-terminal", isPromptAborted: false }]);
    expect(sent).toEqual([]);
  });

  test("aborts the prompt in flight first and then tells the adapter it did", async () => {
    const seen: { cancellation: TurnCancellation; wasSignalAborted: boolean }[] = [];
    let promptSignal: AbortSignal | undefined;
    const { dispatcher, sent } = dispatching({
      prompt: (_, cancellation) => {
        promptSignal = cancellation;
        return new Promise<StopReason>((resolve) => {
          cancellation.addEventListener("abort", () => resolve("cancelled"));
        });
      },
      cancelTurn: (cancellation) => {
        seen.push({ cancellation, wasSignalAborted: promptSignal?.aborted === true });
        return Promise.resolve();
      },
    });

    const answered = dispatcher.receive(prompt(7, "aurora-1", "Keep going"));
    await dispatcher.receive(cancel("aurora-1"));
    await answered;

    expect(seen).toEqual([
      { cancellation: { sessionId: "aurora-1", isPromptAborted: true }, wasSignalAborted: true },
    ]);
    expect(sent).toEqual([{ jsonrpc: "2.0", id: 7, result: { stopReason: "cancelled" } }]);
  });

  test("that fails is reported and answers nothing", async () => {
    const { dispatcher, sent, reported } = dispatching({
      cancelTurn: (cancellation) => {
        if (cancellation.sessionId === "thrown") {
          throw new Error("gone");
        }
        return Promise.reject(new Error("unreachable"));
      },
    });

    await dispatcher.receive(cancel("thrown"));
    await dispatcher.receive(cancel("rejected"));

    expect(reported).toEqual([
      "the turn of thrown could not be cancelled. Error: gone",
      "the turn of rejected could not be cancelled. Error: unreachable",
    ]);
    expect(sent).toEqual([]);
  });
});

describe("closing a session", () => {
  test("answers with an empty result once the adapter closed it", async () => {
    const closed: string[] = [];
    const { dispatcher, sent } = dispatching({
      closeSession: (sessionId) => {
        closed.push(sessionId);
        return Promise.resolve();
      },
    });

    await dispatcher.receive(request(6, "session/close", { sessionId: "aurora-1" }));

    expect(closed).toEqual(["aurora-1"]);
    expect(sent).toEqual([{ jsonrpc: "2.0", id: 6, result: {} }]);
  });
});
