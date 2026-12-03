import { expect, test } from "bun:test";
import { readHookEvent } from "../source/hook/payload.ts";
import { hookBody } from "./body.ts";

const secret = "the prompt of the user";

test("a body gives its session, the event its hook names, its few fields and the process", () => {
  const body = hookBody("first", "preToolUse", {
    cwd: "/Users/someone/blossom",
    toolName: "bash",
    toolArgs: { command: secret },
  });

  expect(readHookEvent(body, 4821)).toEqual({
    sessionIdentifier: "first",
    name: "preToolUse",
    toolName: "bash",
    toolLabel: "Running a command",
    folder: "/Users/someone/blossom",
    promptTitle: undefined,
    notificationType: undefined,
    isInsideASubagent: false,
    isRecoverable: undefined,
    processIdentifier: 4821,
    terminal: undefined,
  });
  expect(JSON.stringify(readHookEvent(body, 4821))).not.toContain(secret);
});

test("the event is the one the hook names, not one the payload carries", () => {
  const body = {
    event: "postToolUse",
    payload: { sessionId: "first", hook_event_name: "agentStop", hookEventName: "agentStop" },
  };

  expect(readHookEvent(body, undefined)?.name).toBe("postToolUse");
});

test("a notification gives its type, written as the reference writes it or in camel case", () => {
  const written = hookBody("first", "notification", {
    hook_event_name: "Notification",
    message: secret,
    notification_type: "permission_prompt",
  });
  const camel = hookBody("first", "notification", { notificationType: "elicitation_dialog" });

  expect(readHookEvent(written, undefined)?.notificationType).toBe("permission_prompt");
  expect(readHookEvent(camel, undefined)?.notificationType).toBe("elicitation_dialog");
});

test("a payload with an agent is inside a subagent, and an error says whether it recovers", () => {
  const inside = hookBody("first", "preToolUse", {
    toolName: "view",
    agentId: "agent-1",
    agentType: "explore",
    parentAgentId: "main",
  });
  const error = hookBody("first", "errorOccurred", {
    error: { message: secret, name: "Error" },
    errorContext: "model_call",
    recoverable: false,
  });

  expect(readHookEvent(inside, undefined)?.isInsideASubagent).toBe(true);
  expect(readHookEvent(error, undefined)?.isRecoverable).toBe(false);
  expect(
    readHookEvent(hookBody("first", "errorOccurred", { recoverable: "no" }), undefined)
      ?.isRecoverable,
  ).toBeUndefined();
});

test("a field that is missing, not a string, empty or too long is no field", () => {
  const body = hookBody("first", "preToolUse", {
    toolName: ["bash"],
    cwd: "x".repeat(4097),
    notification_type: "",
    agentId: 7,
  });

  expect(readHookEvent(body, undefined)).toMatchObject({
    toolName: undefined,
    folder: undefined,
    notificationType: undefined,
    isInsideASubagent: false,
  });
  expect(readHookEvent(hookBody("first", "agentStop"), undefined)).toMatchObject({
    toolName: undefined,
    folder: undefined,
  });
});

test("a body without a named event, a payload or a session is no event", () => {
  const bodies: unknown[] = [
    null,
    "agentStop",
    [],
    { event: "agentStop" },
    { payload: { sessionId: "first" } },
    { event: 3, payload: { sessionId: "first" } },
    { event: "agentStop", payload: [] },
    { event: "agentStop", payload: "first" },
    { event: "agentStop", payload: { session_id: "first" } },
    { event: "agentStop", payload: { sessionId: 1 } },
    hookBody("", "agentStop"),
    hookBody("a".repeat(129), "agentStop"),
  ];

  for (const body of bodies) {
    expect(readHookEvent(body, undefined)).toBeUndefined();
  }
  expect(readHookEvent(hookBody("a".repeat(128), "agentStop"), undefined)).toBeDefined();
});
