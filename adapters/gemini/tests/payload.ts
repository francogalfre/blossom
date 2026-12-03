import { expect, test } from "bun:test";
import { readHookEvent } from "../source/hook/payload.ts";
import { hookBody } from "./body.ts";

test("a body gives its session, its event and the process", () => {
  expect(readHookEvent(hookBody("first", "Notification"), 4821)).toEqual({
    sessionIdentifier: "first",
    name: "Notification",
    folder: undefined,
    processIdentifier: 4821,
    terminal: undefined,
  });
});

test("a body with more fields gives the same event", () => {
  const body = { ...hookBody("first", "AfterAgent"), prompt: "hi", tool_input: {} };

  expect(readHookEvent(body, undefined)).toEqual({
    sessionIdentifier: "first",
    name: "AfterAgent",
    folder: undefined,
    processIdentifier: undefined,
    terminal: undefined,
  });
});

test("the folder of the first hook of a turn is read, and nothing else of it", () => {
  const body = { ...hookBody("first", "BeforeAgent"), cwd: "/Users/someone/blossom" };

  expect(readHookEvent(body, 4821)).toEqual({
    sessionIdentifier: "first",
    name: "BeforeAgent",
    folder: "/Users/someone/blossom",
    processIdentifier: 4821,
    terminal: undefined,
  });
  expect(readHookEvent({ ...body, cwd: 7 }, 4821)?.folder).toBeUndefined();
});

test("a body without a session or an event name is no event", () => {
  const bodies: unknown[] = [
    undefined,
    null,
    "BeforeAgent",
    [],
    { hook_event_name: "BeforeAgent" },
    { session_id: "first" },
    { session_id: 7, hook_event_name: "BeforeAgent" },
    { session_id: "first", hook_event_name: ["BeforeAgent"] },
  ];

  for (const body of bodies) {
    expect(readHookEvent(body, 4821)).toBeUndefined();
  }
});
