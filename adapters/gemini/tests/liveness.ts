import { expect, test } from "bun:test";
import { SessionTracker } from "../source/session/tracker.ts";
import { RecordingHost } from "./host.ts";
import { eventOf, uncapturedPayload } from "./uncaptured.ts";

class Processes {
  readonly #living = new Set<number>();
  readonly asked: number[] = [];

  readonly exists = (processIdentifier: number): boolean => {
    this.asked.push(processIdentifier);
    return this.#living.has(processIdentifier);
  };

  start(processIdentifier: number): void {
    this.#living.add(processIdentifier);
  }

  end(processIdentifier: number): void {
    this.#living.delete(processIdentifier);
  }
}

function scene(): { host: RecordingHost; processes: Processes; tracker: SessionTracker } {
  const host = new RecordingHost();
  const processes = new Processes();
  return { host, processes, tracker: new SessionTracker(host, "gemini", processes.exists) };
}

test("a session whose process is gone closes", () => {
  const { host, processes, tracker } = scene();
  processes.start(4821);
  tracker.observe(eventOf(uncapturedPayload("first", "BeforeAgent"), 4821));

  tracker.closeSessionsWhoseProcessIsGone();
  processes.end(4821);
  tracker.closeSessionsWhoseProcessIsGone();
  tracker.closeSessionsWhoseProcessIsGone();

  expect(host.calls).toEqual(["started first gemini", "closed first"]);
});

test("a session with no known process is left alone", () => {
  const { host, processes, tracker } = scene();
  tracker.observe(eventOf(uncapturedPayload("first", "BeforeAgent")));

  tracker.closeSessionsWhoseProcessIsGone();

  expect(host.calls).toEqual(["started first gemini"]);
  expect(processes.asked).toEqual([]);
});

test("an event that names no process keeps the process the session had", () => {
  const { host, processes, tracker } = scene();
  processes.start(4821);
  tracker.observe(eventOf(uncapturedPayload("first", "BeforeAgent"), 4821));
  tracker.observe(eventOf(uncapturedPayload("first", "AfterAgent")));
  processes.end(4821);

  tracker.closeSessionsWhoseProcessIsGone();

  expect(host.calls).toEqual(["started first gemini", "completed first", "closed first"]);
});

test("the last process that reported for a session is the one watched", () => {
  const { host, processes, tracker } = scene();
  processes.start(4821);
  processes.start(4822);
  tracker.observe(eventOf(uncapturedPayload("first", "BeforeAgent"), 4821));
  tracker.observe(eventOf(uncapturedPayload("first", "AfterAgent"), 4822));
  processes.end(4821);

  tracker.closeSessionsWhoseProcessIsGone();
  expect(host.calls).toEqual(["started first gemini", "completed first"]);

  processes.end(4822);
  tracker.closeSessionsWhoseProcessIsGone();
  expect(host.calls).toEqual(["started first gemini", "completed first", "closed first"]);
});

test("an event that starts nothing gives no process to watch", () => {
  const { processes, tracker } = scene();
  tracker.observe(eventOf(uncapturedPayload("first", "SessionStart"), 4821));

  tracker.closeSessionsWhoseProcessIsGone();

  expect(processes.asked).toEqual([]);
});
