import { expect, test } from "bun:test";
import type { Message } from "../source/protocol/message.ts";
import { answerLimits } from "../source/serve.ts";

function recorded(): { sent: Message[]; send: (message: Message) => void } {
  const sent: Message[] = [];
  return { sent, send: (message) => sent.push(message) };
}

test("a reading of limits answers the request with the agent it names", async () => {
  const transport = recorded();
  const asked: string[] = [];

  await answerLimits(transport, 4, { agentId: "codex" }, (agentId) => {
    asked.push(agentId);
    return Promise.resolve({
      status: "read",
      windows: [{ bucket: "codex", usedPercent: 62, windowMinutes: 300, resetsAt: 1 }],
    });
  });

  expect(asked).toEqual(["codex"]);
  expect(transport.sent).toEqual([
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
  const transport = recorded();

  await answerLimits(transport, 5, { agentId: "claude" }, () =>
    Promise.reject(new Error("broken")),
  );

  expect(transport.sent).toEqual([{ jsonrpc: "2.0", id: 5, result: { status: "failed" } }]);
});
