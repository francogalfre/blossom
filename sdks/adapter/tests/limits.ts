import { expect, test } from "bun:test";
import { Dispatcher } from "../source/acting/dispatcher.ts";
import type { Handlers } from "../source/handlers.ts";
import type { Message } from "../source/protocol/message.ts";

function dispatching(handlers: Handlers): { dispatcher: Dispatcher; sent: Message[] } {
  const sent: Message[] = [];
  const transport = { send: (message: Message) => sent.push(message) };
  return { dispatcher: new Dispatcher(transport, handlers, () => {}), sent };
}

function read(id: number, agentId: string): Message {
  return { jsonrpc: "2.0", id, method: "limits/read", params: { agentId } };
}

test("a reading of limits answers the request with the agent it names", async () => {
  const asked: string[] = [];
  const { dispatcher, sent } = dispatching({
    readLimits: (agentId) => {
      asked.push(agentId);
      return Promise.resolve({
        status: "read",
        windows: [{ bucket: "codex", usedPercent: 62, windowMinutes: 300, resetsAt: 1 }],
      });
    },
  });

  await dispatcher.receive(read(4, "codex"));

  expect(asked).toEqual(["codex"]);
  expect(sent).toEqual([
    {
      jsonrpc: "2.0",
      id: 4,
      result: {
        status: "read",
        windows: [{ bucket: "codex", usedPercent: 62, windowMinutes: 300, resetsAt: 1 }],
      },
    },
  ]);
});

test("a reader that throws answers that the reading failed", async () => {
  const { dispatcher, sent } = dispatching({
    readLimits: () => Promise.reject(new Error("broken")),
  });

  await dispatcher.receive(read(5, "claude"));

  expect(sent).toEqual([{ jsonrpc: "2.0", id: 5, result: { status: "failed" } }]);
});

test("an adapter without a reader has no limits to read", async () => {
  const { dispatcher, sent } = dispatching({});

  await dispatcher.receive(read(6, "aurora"));

  expect(sent).toEqual([{ jsonrpc: "2.0", id: 6, result: { status: "unavailable" } }]);
});
