import { expect, test } from "bun:test";
import { SessionTracker } from "../source/session/tracker.ts";
import { eventOf, hookBody } from "./body.ts";
import { RecordingHost } from "./host.ts";

const processThatLives = (): boolean => true;

function replay(...events: [string, string][]): string[] {
  const host = new RecordingHost();
  const tracker = new SessionTracker(host, "gemini", processThatLives);
  for (const [sessionIdentifier, eventName] of events) {
    tracker.observe(eventOf(hookBody(sessionIdentifier, eventName)));
  }
  return host.calls;
}

test("a session that only opened shows nothing", () => {
  expect(replay(["first", "SessionStart"])).toEqual([]);
});

test("a session starts working with its first prompt", () => {
  expect(replay(["first", "SessionStart"], ["first", "BeforeAgent"])).toEqual([
    "started first gemini",
  ]);
});

test("the end of a turn is done and the next prompt works again", () => {
  expect(
    replay(
      ["first", "BeforeAgent"],
      ["first", "AfterAgent"],
      ["first", "BeforeAgent"],
      ["first", "AfterAgent"],
    ),
  ).toEqual(["started first gemini", "completed first", "working first", "completed first"]);
});

test("a status is reported once while it does not change", () => {
  expect(
    replay(
      ["first", "BeforeAgent"],
      ["first", "BeforeTool"],
      ["first", "AfterTool"],
      ["first", "BeforeTool"],
      ["first", "AfterTool"],
    ),
  ).toEqual(["started first gemini"]);
});

test("a confirmation makes the session wait for the user and raises no request", () => {
  expect(
    replay(["first", "BeforeAgent"], ["first", "BeforeTool"], ["first", "Notification"]),
  ).toEqual(["started first gemini", "requires_action first"]);
});

test("a tool that ran after a confirmation ends the wait", () => {
  expect(
    replay(
      ["first", "BeforeAgent"],
      ["first", "BeforeTool"],
      ["first", "Notification"],
      ["first", "AfterTool"],
      ["first", "AfterAgent"],
    ),
  ).toEqual(["started first gemini", "requires_action first", "working first", "completed first"]);
});

test("another call checked while a confirmation waits does not end the wait", () => {
  expect(
    replay(
      ["first", "BeforeAgent"],
      ["first", "BeforeTool"],
      ["first", "Notification"],
      ["first", "BeforeTool"],
      ["first", "BeforeTool"],
    ),
  ).toEqual(["started first gemini", "requires_action first"]);
});

test("a confirmation denied in gemini cli waits until the next prompt", () => {
  expect(
    replay(
      ["first", "BeforeAgent"],
      ["first", "BeforeTool"],
      ["first", "Notification"],
      ["first", "BeforeAgent"],
    ),
  ).toEqual(["started first gemini", "requires_action first", "working first"]);
});

test("a confirmation of a session it did not know starts it", () => {
  expect(replay(["first", "Notification"])).toEqual([
    "started first gemini",
    "requires_action first",
  ]);
});

test("a session first seen at the end of its turn starts and is done", () => {
  expect(replay(["first", "AfterAgent"])).toEqual(["started first gemini", "completed first"]);
});

test("a session first seen at a tool starts working", () => {
  expect(replay(["first", "BeforeTool"], ["second", "AfterTool"])).toEqual([
    "started first gemini",
    "started second gemini",
  ]);
});

test("events the adapter does not translate change nothing and start nothing", () => {
  expect(
    replay(
      ["first", "PreCompress"],
      ["first", "BeforeModel"],
      ["first", "AfterModel"],
      ["first", "BeforeToolSelection"],
      ["second", "BeforeAgent"],
      ["second", "AfterAgent"],
      ["second", "PreCompress"],
      ["second", "SessionStart"],
    ),
  ).toEqual(["started second gemini", "completed second"]);
});

test("the end of a session closes it, and only a session it knows", () => {
  expect(
    replay(
      ["first", "BeforeAgent"],
      ["first", "SessionEnd"],
      ["second", "SessionEnd"],
      ["first", "SessionEnd"],
    ),
  ).toEqual(["started first gemini", "closed first"]);
});

test("clear closes the session and the next prompt starts the new one", () => {
  expect(
    replay(
      ["first", "BeforeAgent"],
      ["first", "AfterAgent"],
      ["first", "SessionEnd"],
      ["second", "SessionStart"],
      ["second", "BeforeAgent"],
    ),
  ).toEqual(["started first gemini", "completed first", "closed first", "started second gemini"]);
});

test("two sessions at once stay apart", () => {
  expect(
    replay(
      ["first", "BeforeAgent"],
      ["second", "BeforeAgent"],
      ["second", "Notification"],
      ["first", "AfterAgent"],
      ["second", "AfterTool"],
      ["second", "SessionEnd"],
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
    replay(["first", "BeforeAgent"], ["first", "SessionEnd"], ["first", "BeforeAgent"]),
  ).toEqual(["started first gemini", "closed first", "started first gemini"]);
});

test("a session is named after the folder of its first hook that has one", () => {
  const host = new RecordingHost();
  const tracker = new SessionTracker(host, "gemini", processThatLives);

  tracker.observe(eventOf(hookBody("first", "BeforeTool")));
  tracker.observe(eventOf({ ...hookBody("first", "BeforeAgent"), cwd: "/projects/blossom" }));
  tracker.observe(eventOf({ ...hookBody("first", "BeforeAgent"), cwd: "/projects/other" }));

  expect(host.titles).toEqual(["first blossom undefined undefined"]);
});

test("a session is placed in the terminal the first hook of its turn found", () => {
  const host = new RecordingHost();
  const tracker = new SessionTracker(host, "gemini", processThatLives);
  const terminal = { device: "/dev/ttys004", program: "Apple_Terminal" };

  tracker.observe(eventOf(hookBody("first", "SessionStart"), undefined, terminal));
  tracker.observe(eventOf(hookBody("first", "BeforeAgent"), 4821, terminal));
  tracker.observe(eventOf(hookBody("first", "BeforeTool"), 4821));

  expect(host.places).toEqual(["first in Apple_Terminal /dev/ttys004"]);
});
