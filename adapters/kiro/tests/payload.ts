import { expect, test } from "bun:test";
import { readHookEvent } from "../source/hook/payload.ts";
import { hook } from "./body.ts";

const secret = "the content of a file";

test("a payload gives its session, its event, its tool and the process", () => {
  const payload = hook("first", "PreToolUse", {
    tool_name: "read_file",
    tool_input: { path: "/Users/someone/blossom/notes.md" },
  });

  expect(readHookEvent(payload, 4821)).toEqual({
    sessionIdentifier: "first",
    name: "PreToolUse",
    toolName: "read_file",
    toolInput: { path: "/Users/someone/blossom/notes.md" },
    toolLabel: "Read notes.md",
    hasToolFailed: false,
    folder: "/Users/someone/blossom",
    promptTitle: undefined,
    processIdentifier: 4821,
    terminal: undefined,
  });
});

test("the prompt of the event that submits it gives a title and nothing more of its text", () => {
  const payload = hook("first", "UserPromptSubmit", {
    prompt: `Fix the flaky notch tests\n${secret}`,
  });

  const event = readHookEvent(payload, undefined);

  expect(event?.promptTitle).toBe("Fix the flaky notch tests");
  expect(JSON.stringify(event)).not.toContain(secret);
});

function ran(response: unknown): boolean | undefined {
  const payload = hook("first", "PostToolUse", { tool_name: "read_file", tool_response: response });
  return readHookEvent(payload, undefined)?.hasToolFailed;
}

test("a tool that answers it did not succeed has failed, and any other answer has not", () => {
  expect(ran({ success: false, result: [secret] })).toBe(true);
  expect(ran({ success: true, result: [secret] })).toBe(false);
  expect(ran({ result: [secret] })).toBe(false);
  expect(ran("failed")).toBe(false);
  expect(ran(undefined)).toBe(false);
});

test("an event named in camel case is read as its trigger in pascal case", () => {
  expect(readHookEvent(hook("first", "permissionRequest"), undefined)?.name).toBe(
    "PermissionRequest",
  );
  expect(readHookEvent(hook("first", "stop"), undefined)?.name).toBe("Stop");
});

test("a field that is missing, not a string, empty or too long is no field", () => {
  const payload = hook("first", "PreToolUse", { tool_name: ["read_file"], cwd: "x".repeat(4097) });

  expect(readHookEvent(payload, undefined)).toMatchObject({
    toolName: undefined,
    toolLabel: undefined,
    folder: undefined,
  });
  expect(readHookEvent(hook("first", "Stop", { cwd: "" }), undefined)?.folder).toBeUndefined();
});

test("a payload without a session or an event is no event", () => {
  const payloads: unknown[] = [
    null,
    "Stop",
    [],
    { hook_event_name: "Stop" },
    { session_id: "first" },
    { session_id: 1, hook_event_name: "Stop" },
    { session_id: "first", hook_event_name: 7 },
    { sessionId: "first", hookEventName: "Stop" },
    hook("", "Stop"),
    hook("first", ""),
    hook("a".repeat(129), "Stop"),
    hook("first", "S".repeat(65)),
  ];

  for (const payload of payloads) {
    expect(readHookEvent(payload, undefined)).toBeUndefined();
  }
  expect(readHookEvent(hook("a".repeat(128), "Stop"), undefined)).toBeDefined();
});
