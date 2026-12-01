import { expect, test } from "bun:test";
import { SessionTracker } from "../source/session/tracker.ts";
import { Clock } from "./clock.ts";
import { RecordingHost } from "./host.ts";
import { eventOf, hook, modelRequest } from "./payload.ts";

const millisecondsAFailureWaits = 65_000;
const failedAttempt = { status: "failed", error: "stream disconnected", response_id: null };

function openScene(): { host: RecordingHost; tracker: SessionTracker; clock: Clock } {
  const host = new RecordingHost();
  const clock = new Clock();
  const tracker = new SessionTracker(
    host,
    "codex",
    () => true,
    millisecondsAFailureWaits,
    clock.runAfter,
  );
  tracker.observe(eventOf(hook("first", "UserPromptSubmit")));
  return { host, tracker, clock };
}

test("a failed request followed by nothing fails the session once the wait is over", () => {
  const { host, tracker, clock } = openScene();
  tracker.observe(eventOf(modelRequest("first", "PostModelRequest", failedAttempt)));
  clock.advance(millisecondsAFailureWaits - 1);

  expect(host.calls).toEqual(["started first codex"]);

  clock.advance(1);

  expect(host.calls).toEqual(["started first codex", "failed first"]);
});

test("a retry within the wait keeps the session working and reports nothing", () => {
  const { host, tracker, clock } = openScene();
  tracker.observe(eventOf(modelRequest("first", "PostModelRequest", failedAttempt)));
  clock.advance(60_000);
  tracker.observe(eventOf(modelRequest("first", "PreModelRequest", { attempt_number: 2 })));
  clock.advance(millisecondsAFailureWaits);

  expect(host.calls).toEqual(["started first codex"]);
});

test("any other event of the session within the wait keeps it working, and a later failure waits again", () => {
  for (const other of [
    modelRequest("first", "PreModelRequest", { agent_id: "helper", agent_type: "explorer" }),
    modelRequest("first", "PostModelRequest", { status: "cancelled", error: null }),
    hook("first", "PermissionRequest", { agent_id: "helper", tool_name: "Bash", tool_input: {} }),
  ]) {
    const { host, tracker, clock } = openScene();
    tracker.observe(eventOf(modelRequest("first", "PostModelRequest", failedAttempt)));
    clock.advance(30_000);
    tracker.observe(eventOf(other));
    clock.advance(millisecondsAFailureWaits);

    expect(host.calls).toEqual(["started first codex"]);

    tracker.observe(eventOf(modelRequest("first", "PostModelRequest", failedAttempt)));
    clock.advance(millisecondsAFailureWaits);

    expect(host.calls).toEqual(["started first codex", "failed first"]);
  }
});

test("a failure of another session does not wait on this one", () => {
  const { host, tracker, clock } = openScene();
  tracker.observe(eventOf(hook("second", "UserPromptSubmit")));
  tracker.observe(eventOf(modelRequest("first", "PostModelRequest", failedAttempt)));
  tracker.observe(eventOf(hook("second", "Stop")));
  clock.advance(millisecondsAFailureWaits);

  expect(host.calls).toEqual([
    "started first codex",
    "started second codex",
    "completed second",
    "failed first",
  ]);
});

test("a turn that stops, is interrupted or ends within the wait reports that instead", () => {
  for (const [ending, report] of [
    [hook("first", "Stop"), "completed first"],
    [hook("first", "Interrupt"), "completed first"],
    [hook("first", "SessionEnd"), "closed first"],
  ] as const) {
    const { host, tracker, clock } = openScene();
    tracker.observe(eventOf(modelRequest("first", "PostModelRequest", failedAttempt)));
    tracker.observe(eventOf(ending));
    clock.advance(millisecondsAFailureWaits);

    expect(host.calls).toEqual(["started first codex", report]);
  }
});

test("a session whose process is gone within the wait is closed and never fails", () => {
  const host = new RecordingHost();
  const clock = new Clock();
  const tracker = new SessionTracker(
    host,
    "codex",
    () => false,
    millisecondsAFailureWaits,
    clock.runAfter,
  );
  tracker.observe(eventOf(hook("first", "UserPromptSubmit"), 4821));
  tracker.observe(eventOf(modelRequest("first", "PostModelRequest", failedAttempt)));
  tracker.closeSessionsWhoseProcessIsGone();
  clock.advance(millisecondsAFailureWaits);

  expect(host.calls).toEqual(["started first codex", "closed first"]);
});

test("a request that is cancelled, completed, of a subagent or of a background compaction fails nothing", () => {
  const { host, tracker, clock } = openScene();
  for (const fields of [
    { status: "cancelled", error: null },
    { status: "completed" },
    { ...failedAttempt, agent_id: "helper", agent_type: "explorer" },
    { ...failedAttempt, kind: "background_compaction" },
  ]) {
    tracker.observe(eventOf(modelRequest("first", "PostModelRequest", fields)));
  }
  clock.advance(millisecondsAFailureWaits);

  expect(host.calls).toEqual(["started first codex"]);
});

test("a failed request of a foreground compaction fails the session", () => {
  const { host, tracker, clock } = openScene();
  tracker.observe(
    eventOf(
      modelRequest("first", "PostModelRequest", {
        ...failedAttempt,
        kind: "foreground_compaction",
      }),
    ),
  );
  clock.advance(millisecondsAFailureWaits);

  expect(host.calls).toEqual(["started first codex", "failed first"]);
});
