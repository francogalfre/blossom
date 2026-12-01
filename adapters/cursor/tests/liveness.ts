import { expect, test } from "bun:test";
import { SessionTracker } from "../source/session/tracker.ts";
import { eventOf, hookBody } from "./body.ts";
import { RecordingHost } from "./host.ts";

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
  return { host, processes, tracker: new SessionTracker(host, "cursor", processes.exists) };
}

test("a session whose process is gone closes, once", () => {
  const { host, processes, tracker } = scene();
  processes.start(4821);
  tracker.observe(eventOf(hookBody("first", "beforeSubmitPrompt"), 4821));
  tracker.observe(eventOf(hookBody("first", "preToolUse", { tool_name: "Shell" }), 4821));

  tracker.closeSessionsWhoseProcessIsGone();
  processes.end(4821);
  tracker.closeSessionsWhoseProcessIsGone();
  tracker.closeSessionsWhoseProcessIsGone();

  expect(host.calls).toEqual(["started first cursor", "closed first"]);
});

test("a process is watched only once two events in a row name it", () => {
  const { host, processes, tracker } = scene();
  tracker.observe(eventOf(hookBody("first", "beforeSubmitPrompt"), 4821));
  tracker.observe(eventOf(hookBody("first", "preToolUse", { tool_name: "Shell" }), 4822));
  tracker.observe(eventOf(hookBody("first", "postToolUse", { tool_name: "Shell" }), 4823));

  tracker.closeSessionsWhoseProcessIsGone();

  expect(host.calls).toEqual(["started first cursor"]);
  expect(processes.asked).toEqual([]);
});

test("a session with no known process is left alone", () => {
  const { host, processes, tracker } = scene();
  tracker.observe(eventOf(hookBody("first", "beforeSubmitPrompt")));

  tracker.closeSessionsWhoseProcessIsGone();

  expect(host.calls).toEqual(["started first cursor"]);
  expect(processes.asked).toEqual([]);
});

test("the last process that reported for a session is the one watched", () => {
  const { host, processes, tracker } = scene();
  processes.start(4821);
  processes.start(4822);
  tracker.observe(eventOf(hookBody("first", "beforeSubmitPrompt"), 4821));
  tracker.observe(eventOf(hookBody("first", "preToolUse", { tool_name: "Shell" }), 4821));
  tracker.observe(eventOf(hookBody("first", "postToolUse", { tool_name: "Shell" }), 4822));
  tracker.observe(eventOf(hookBody("first", "stop", { status: "completed" }), 4822));
  tracker.observe(eventOf(hookBody("first", "preToolUse", { tool_name: "Shell" })));
  processes.end(4821);

  tracker.closeSessionsWhoseProcessIsGone();
  expect(host.calls).toEqual(["started first cursor", "completed first", "working first"]);

  processes.end(4822);
  tracker.closeSessionsWhoseProcessIsGone();
  expect(host.calls.at(-1)).toBe("closed first");
});

test("an event of a session it never started gives no process to watch", () => {
  const { processes, tracker } = scene();
  tracker.observe(eventOf(hookBody("first", "preToolUse", { tool_name: "Shell" }), 4821));

  tracker.closeSessionsWhoseProcessIsGone();

  expect(processes.asked).toEqual([]);
});
