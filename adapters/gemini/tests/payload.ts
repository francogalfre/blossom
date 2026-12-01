import { expect, test } from "bun:test";
import { readHookEvent } from "../source/hook/payload.ts";
import { confirmation, uncapturedPayload } from "./uncaptured.ts";

test("a payload gives its session, its event, its notification and the process", () => {
  expect(readHookEvent(uncapturedPayload("first", "Notification", confirmation), 4821)).toEqual({
    sessionIdentifier: "first",
    name: "Notification",
    notificationType: "ToolPermission",
    processIdentifier: 4821,
  });
});

test("a payload without a notification type has none", () => {
  expect(readHookEvent(uncapturedPayload("first", "AfterAgent"), undefined)).toEqual({
    sessionIdentifier: "first",
    name: "AfterAgent",
    notificationType: undefined,
    processIdentifier: undefined,
  });
});

test("a notification type that is not text is no notification type", () => {
  const payload = uncapturedPayload("first", "Notification", { notification_type: 7 });

  expect(readHookEvent(payload, undefined)?.notificationType).toBeUndefined();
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
