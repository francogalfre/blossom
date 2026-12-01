import { expect, test } from "bun:test";
import { SessionTracker } from "../source/session/tracker.ts";
import { RecordingHost } from "./host.ts";
import { confirmation, eventOf, uncapturedPayload } from "./uncaptured.ts";

const processThatLives = (): boolean => true;

function replay(...events: [string, string, object?][]): string[] {
  const host = new RecordingHost();
  const tracker = new SessionTracker(host, "gemini", processThatLives);
  for (const [sessionIdentifier, eventName, fields] of events) {
    tracker.observe(eventOf(uncapturedPayload(sessionIdentifier, eventName, fields)));
  }
  return host.calls;
}

test("a session that only opened shows nothing", () => {
  expect(replay(["first", "SessionStart", { source: "startup" }])).toEqual([]);
});

test("a session starts working with its first prompt", () => {
  expect(
    replay(
      ["first", "SessionStart", { source: "startup" }],
      ["first", "BeforeAgent", { prompt: "hi" }],
    ),
  ).toEqual(["started first gemini"]);
});

test("the end of a turn is done and the next prompt works again", () => {
  expect(
    replay(
      ["first", "BeforeAgent", { prompt: "hi" }],
      ["first", "AfterAgent", { prompt: "hi", prompt_response: "Hello.", stop_hook_active: false }],
      ["first", "BeforeAgent", { prompt: "again" }],
      [
        "first",
        "AfterAgent",
        { prompt: "again", prompt_response: "Again.", stop_hook_active: false },
      ],
    ),
  ).toEqual(["started first gemini", "completed first", "working first", "completed first"]);
});

test("a status is reported once while it does not change", () => {
  expect(
    replay(
      ["first", "BeforeAgent"],
      ["first", "BeforeTool", { tool_name: "read_file", tool_input: { file_path: "a" } }],
      ["first", "AfterTool", { tool_name: "read_file", tool_input: { file_path: "a" } }],
      ["first", "BeforeTool", { tool_name: "glob", tool_input: { pattern: "*" } }],
      ["first", "AfterTool", { tool_name: "glob", tool_input: { pattern: "*" } }],
    ),
  ).toEqual(["started first gemini"]);
});

test("a confirmation makes the session wait for the user and raises no request", () => {
  expect(
    replay(
      ["first", "BeforeAgent"],
      ["first", "BeforeTool", { tool_name: "run_shell_command" }],
      ["first", "Notification", confirmation],
    ),
  ).toEqual(["started first gemini", "requires_action first"]);
});

test("a tool that ran after a confirmation ends the wait", () => {
  expect(
    replay(
      ["first", "BeforeAgent"],
      ["first", "BeforeTool", { tool_name: "run_shell_command" }],
      ["first", "Notification", confirmation],
      ["first", "AfterTool", { tool_name: "run_shell_command" }],
      ["first", "AfterAgent"],
    ),
  ).toEqual(["started first gemini", "requires_action first", "working first", "completed first"]);
});

test("a confirmation denied in gemini cli waits until the next prompt", () => {
  expect(
    replay(
      ["first", "BeforeAgent"],
      ["first", "BeforeTool", { tool_name: "run_shell_command" }],
      ["first", "Notification", confirmation],
      ["first", "BeforeAgent"],
    ),
  ).toEqual(["started first gemini", "requires_action first", "working first"]);
});

test("a confirmation of a session it did not know starts it", () => {
  expect(replay(["first", "Notification", confirmation])).toEqual([
    "started first gemini",
    "requires_action first",
  ]);
});

test("a session first seen at the end of its turn starts and is done", () => {
  expect(replay(["first", "AfterAgent"])).toEqual(["started first gemini", "completed first"]);
});

test("a notification of another kind changes nothing and starts nothing", () => {
  expect(
    replay(
      ["first", "Notification", { notification_type: "Other" }],
      ["second", "BeforeAgent"],
      ["second", "Notification", { notification_type: "Other" }],
      ["second", "Notification"],
    ),
  ).toEqual(["started second gemini"]);
});

test("events the adapter does not translate change nothing and start nothing", () => {
  expect(
    replay(
      ["first", "PreCompress", { trigger: "auto" }],
      ["first", "BeforeModel"],
      ["first", "AfterModel"],
      ["first", "BeforeToolSelection"],
      ["second", "BeforeAgent"],
      ["second", "AfterAgent"],
      ["second", "PreCompress", { trigger: "manual" }],
      ["second", "SessionStart", { source: "resume" }],
    ),
  ).toEqual(["started second gemini", "completed second"]);
});

test("the end of a session closes it, and only a session it knows", () => {
  expect(
    replay(
      ["first", "BeforeAgent"],
      ["first", "SessionEnd", { reason: "exit" }],
      ["second", "SessionEnd", { reason: "exit" }],
      ["first", "SessionEnd", { reason: "exit" }],
    ),
  ).toEqual(["started first gemini", "closed first"]);
});

test("clear closes the session and the next prompt starts the new one", () => {
  expect(
    replay(
      ["first", "BeforeAgent"],
      ["first", "AfterAgent"],
      ["first", "SessionEnd", { reason: "clear" }],
      ["second", "SessionStart", { source: "clear" }],
      ["second", "BeforeAgent"],
    ),
  ).toEqual(["started first gemini", "completed first", "closed first", "started second gemini"]);
});

test("two sessions at once stay apart", () => {
  expect(
    replay(
      ["first", "BeforeAgent"],
      ["second", "BeforeAgent"],
      ["second", "Notification", confirmation],
      ["first", "AfterAgent"],
      ["second", "AfterTool"],
      ["second", "SessionEnd", { reason: "exit" }],
    ),
  ).toEqual([
    "started first gemini",
    "started second gemini",
    "requires_action second",
    "completed first",
    "working second",
    "closed second",
  ]);
});

test("a closed session that works again starts again", () => {
  expect(
    replay(
      ["first", "BeforeAgent"],
      ["first", "SessionEnd", { reason: "exit" }],
      ["first", "BeforeAgent"],
    ),
  ).toEqual(["started first gemini", "closed first", "started first gemini"]);
});
