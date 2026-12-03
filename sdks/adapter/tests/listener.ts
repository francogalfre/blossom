import { afterEach, expect, test } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { listenForHooks } from "../source/hook/listener.ts";

const root = mkdtempSync("/tmp/blossom");
const socketPath = join(root, "listener", "socket");
const stops: (() => void)[] = [];

afterEach(() => {
  for (const stop of stops.splice(0)) {
    stop();
  }
  rmSync(root, { recursive: true, force: true });
});

async function bodiesOf(posts: { body: string; type: string }[]): Promise<unknown[]> {
  const read: unknown[] = [];
  stops.push(
    await listenForHooks(
      {
        adapterName: "listener",
        read: (body) => {
          read.push(body);
          return undefined;
        },
        awaitsADecision: () => false,
        observe: () => {},
        decide: () => Promise.resolve(undefined),
      },
      socketPath,
      0,
    ),
  );
  for (const { body, type } of posts) {
    await fetch("http://localhost/", {
      unix: socketPath,
      method: "POST",
      body,
      headers: { "Content-Type": type },
    });
  }
  return read;
}

test("a form reaches the receiver as its fields, each once and decoded, and json as before", async () => {
  const fields = new URLSearchParams({
    event: "tool_call_before",
    arguments: `{"path":"/a b/c.rs"}\n$(touch x)&event=forged`,
  });

  const read = await bodiesOf([
    { body: fields.toString(), type: "application/x-www-form-urlencoded" },
    { body: '{"event":"Stop"}', type: "application/json" },
    { body: "event=Stop", type: "text/plain" },
  ]);

  expect(read).toEqual([
    { event: "tool_call_before", arguments: `{"path":"/a b/c.rs"}\n$(touch x)&event=forged` },
    { event: "Stop" },
    undefined,
  ]);
});
