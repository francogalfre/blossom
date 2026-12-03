import { expect, test } from "bun:test";
import { readHookEvent } from "../source/hook/payload.ts";
import { hookBody } from "./body.ts";

test("a body gives its session, its event, its fields and the process", () => {
  const body = hookBody("first", "preToolUse", { tool_name: "Shell" });

  expect(readHookEvent(body, 4821)).toEqual({
    sessionIdentifier: "first",
    name: "preToolUse",
    toolName: "Shell",
    status: undefined,
    folder: undefined,
    processIdentifier: 4821,
    terminal: undefined,
  });
});

test("a field that is not a string, or is empty, is no field", () => {
  const body = { ...hookBody("first", "stop"), status: 3, folder: "", tool_name: ["Shell"] };

  expect(readHookEvent(body, undefined)).toEqual({
    sessionIdentifier: "first",
    name: "stop",
    toolName: undefined,
    status: undefined,
    folder: undefined,
    processIdentifier: undefined,
    terminal: undefined,
  });
});

test("a body without a session or an event name is no event", () => {
  expect(readHookEvent({ session_id: "first" }, undefined)).toBeUndefined();
  expect(readHookEvent({ hook_event_name: "stop" }, undefined)).toBeUndefined();
  expect(readHookEvent({ session_id: 1, hook_event_name: "stop" }, undefined)).toBeUndefined();
  expect(readHookEvent(null, undefined)).toBeUndefined();
  expect(readHookEvent("stop", undefined)).toBeUndefined();
});

test("a field the hooks could not have sent is no field, and an odd session is no event", () => {
  const body = {
    ...hookBody("first", "preToolUse"),
    tool_name: "a tool",
    status: "finished",
    folder: "x".repeat(4097),
  };

  expect(readHookEvent(body, undefined)).toMatchObject({
    toolName: undefined,
    status: undefined,
    folder: undefined,
  });
  for (const sessionIdentifier of ["", "a b", "a".repeat(65), "café", "a\nb"]) {
    expect(readHookEvent(hookBody(sessionIdentifier, "stop"), undefined)).toBeUndefined();
  }
});
