import { expect, test } from "bun:test";
import { eventsOf } from "../source/service/stream.ts";

function streamOf(chunks: string[]): ReadableStream<Uint8Array> {
  const encoder = new TextEncoder();
  return new ReadableStream({
    start(controller) {
      for (const chunk of chunks) {
        controller.enqueue(encoder.encode(chunk));
      }
      controller.close();
    },
  });
}

async function collected(chunks: string[]): Promise<unknown[]> {
  const events: unknown[] = [];
  for await (const event of eventsOf(streamOf(chunks))) {
    events.push(event);
  }
  return events;
}

test("each block of data lines is one event, whatever the chunks it arrives in", async () => {
  const text = 'data: {"a":1}\n\ndata: {"b":\ndata: 2}\n\n: a comment\nid: 3\ndata:{"c":3}\n\n';
  const everyCharacter = [...text];

  expect(await collected([text])).toEqual([{ a: 1 }, { b: 2 }, { c: 3 }]);
  expect(await collected(everyCharacter)).toEqual([{ a: 1 }, { b: 2 }, { c: 3 }]);
});

test("carriage returns end lines, also when one is split from its line feed", async () => {
  expect(await collected(['data: {"a":1}\r', "\n\r", '\ndata: {"b":2}\r\r'])).toEqual([
    { a: 1 },
    { b: 2 },
  ]);
});

test("a block that is not json, or has no data, is skipped and the stream goes on", async () => {
  expect(
    await collected(["data: {broken\n\n", ": ping\n\n", "event: x\n\n", 'data: {"a":1}\n\n']),
  ).toEqual([{ a: 1 }]);
});

test("an event that grows past sixteen mebibytes ends the stream", async () => {
  const chunk = "x".repeat(1024 * 1024);
  const chunks = ['data: {"a":1}\n\ndata: "', ...Array.from({ length: 17 }, () => chunk)];
  const events: unknown[] = [];

  const reading = (async () => {
    for await (const event of eventsOf(streamOf(chunks))) {
      events.push(event);
    }
  })();

  expect(reading).rejects.toThrow("too large");
  await reading.catch(() => {});
  expect(events).toEqual([{ a: 1 }]);
});
