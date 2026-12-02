import { expect, test } from "bun:test";
import { SessionTracker } from "../source/session/tracker.ts";
import { eventOf, hook } from "./body.ts";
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
  return { host, processes, tracker: new SessionTracker(host, "kiro", processes.exists) };
}

test("a session whose process is gone closes, once, and its requests are withdrawn", () => {
  const { host, processes, tracker } = scene();
  processes.start(4821);
  tracker.observe(eventOf(hook("first", "UserPromptSubmit"), 4821));
  tracker.observe(eventOf(hook("first", "PreToolUse", { tool_name: "execute_bash" }), 4821));
  void tracker.decide(
    eventOf(hook("first", "PermissionRequest", { tool_name: "execute_bash" }), 4821),
    new AbortController().signal,
  );

  tracker.closeSessionsWhoseProcessIsGone();
  processes.end(4821);
  tracker.closeSessionsWhoseProcessIsGone();
  tracker.closeSessionsWhoseProcessIsGone();

  expect(host.calls).toEqual(["started first kiro", "closed first"]);
  expect(host.withdrawn()).toEqual([true]);
});

test("a process is watched only once two events in a row name it", () => {
  const { host, processes, tracker } = scene();
  tracker.observe(eventOf(hook("first", "UserPromptSubmit"), 4821));
  tracker.observe(eventOf(hook("first", "PreToolUse", { tool_name: "execute_bash" }), 4822));
  tracker.observe(eventOf(hook("first", "PostToolUse", { tool_name: "execute_bash" }), 4823));

  tracker.closeSessionsWhoseProcessIsGone();

  expect(host.calls).toEqual(["started first kiro"]);
  expect(processes.asked).toEqual([]);
});

test("a session with no known process is left alone", () => {
  const { host, processes, tracker } = scene();
  tracker.observe(eventOf(hook("first", "UserPromptSubmit")));

  tracker.closeSessionsWhoseProcessIsGone();

  expect(host.calls).toEqual(["started first kiro"]);
  expect(processes.asked).toEqual([]);
});
