import { expect, test } from "bun:test";
import { SessionTracker } from "../source/session/tracker.ts";
import { Clock } from "./clock.ts";
import { RecordingHost } from "./host.ts";
import { eventOf, hook } from "./payload.ts";

const grace = 1_000;
const subagent = { agent_id: "a515980af7e4ccfd8", agent_type: "general-purpose" };
const runningSubagent = { id: subagent.agent_id, type: "subagent", status: "running" };
const taskNotification = { prompt: "<task-notification>\n<task-id>a515980af7e4ccfd8</task-id>" };
const started = "started first claude";
const working = "working first";
const completed = "completed first";

class Scene {
  readonly host = new RecordingHost();
  readonly clock = new Clock();
  readonly #tracker = new SessionTracker(
    this.host,
    "claude",
    () => true,
    grace,
    this.clock.runAfter,
  );

  observe(eventName: string, fields: object = {}): void {
    this.#tracker.observe(eventOf(hook("first", eventName, fields)));
  }

  endATurnInWhichASubagentStopped(): void {
    this.observe("UserPromptSubmit");
    this.observe("SubagentStart", subagent);
    this.observe("SubagentStop", subagent);
    this.observe("Stop", { background_tasks: [] });
  }
}

test("a subagent that ended before its turn completes the session once", () => {
  const scene = new Scene();
  scene.endATurnInWhichASubagentStopped();

  expect(scene.host.calls).toEqual([started]);

  scene.clock.advance(24);
  scene.observe("UserPromptSubmit", taskNotification);
  scene.clock.advance(grace);

  expect(scene.host.calls).toEqual([started]);

  scene.observe("Stop", { background_tasks: [] });

  expect(scene.host.calls).toEqual([started, completed]);

  scene.clock.advance(grace);

  expect(scene.host.calls).toEqual([started, completed]);
});

test("with no turn of its own after the subagent, the session completes once after the grace", () => {
  const scene = new Scene();
  scene.endATurnInWhichASubagentStopped();
  scene.clock.advance(grace - 1);

  expect(scene.host.calls).toEqual([started]);

  scene.clock.advance(1);

  expect(scene.host.calls).toEqual([started, completed]);

  scene.clock.advance(grace);

  expect(scene.host.calls).toEqual([started, completed]);
});

test("a wait that was given up does not cut the next one short", () => {
  const scene = new Scene();
  scene.endATurnInWhichASubagentStopped();
  scene.clock.advance(grace / 2);
  scene.endATurnInWhichASubagentStopped();
  scene.clock.advance(grace - 1);

  expect(scene.host.calls).toEqual([started]);

  scene.clock.advance(1);

  expect(scene.host.calls).toEqual([started, completed]);
});

test("an idle prompt after a subagent stopped completes the session at once", () => {
  const scene = new Scene();
  scene.observe("UserPromptSubmit");
  scene.observe("SubagentStop", subagent);
  scene.observe("Notification", { notification_type: "idle_prompt" });

  expect(scene.host.calls).toEqual([started, completed]);
});

test("a stop that lists a running subagent makes a session that waited work at once", () => {
  const scene = new Scene();
  scene.observe("UserPromptSubmit");
  scene.observe("SubagentStop", subagent);
  scene.observe("Notification", { notification_type: "permission_prompt" });
  scene.observe("Stop", { background_tasks: [runningSubagent] });

  expect(scene.host.calls).toEqual([started, "requires_action first", working]);
});

test("the stop of an agent of claude code itself leaves the mark of a real subagent", () => {
  const scene = new Scene();
  scene.observe("UserPromptSubmit");
  scene.observe("SubagentStop", subagent);
  scene.observe("SubagentStop", { agent_id: "ac05c06c8616e9e95", agent_type: "" });
  scene.observe("Stop", { background_tasks: [] });

  expect(scene.host.calls).toEqual([started]);

  scene.clock.advance(grace);

  expect(scene.host.calls).toEqual([started, completed]);
});

test("a turn with no subagent completes at once, also after one that had a subagent", () => {
  const scene = new Scene();
  scene.observe("UserPromptSubmit");
  scene.observe("Stop", { background_tasks: [] });

  expect(scene.host.calls).toEqual([started, completed]);

  scene.endATurnInWhichASubagentStopped();
  scene.clock.advance(grace);
  scene.observe("UserPromptSubmit");
  scene.observe("Stop", { background_tasks: [] });

  expect(scene.host.calls).toEqual([started, completed, working, completed, working, completed]);
});

test("a subagent that outlives its turn completes the session at once, after the turn it starts", () => {
  const scene = new Scene();
  scene.observe("UserPromptSubmit");
  scene.observe("SubagentStart", subagent);
  scene.observe("Stop", { background_tasks: [runningSubagent] });
  scene.observe("SubagentStop", { ...subagent, background_tasks: [runningSubagent] });
  scene.observe("UserPromptSubmit", taskNotification);

  expect(scene.host.calls).toEqual([started]);

  scene.observe("Stop", { background_tasks: [] });

  expect(scene.host.calls).toEqual([started, completed]);
});

test("an agent of claude code itself makes nothing wait", () => {
  const scene = new Scene();
  scene.observe("UserPromptSubmit");
  scene.observe("SubagentStop", { agent_id: "ac05c06c8616e9e95", agent_type: "" });
  scene.observe("SubagentStop", { agent_id: "ac05c06c8616e9e95" });
  scene.observe("Stop", { background_tasks: [] });

  expect(scene.host.calls).toEqual([started, completed]);
});

test("the end of the session within the grace closes it with no late completion", () => {
  const scene = new Scene();
  scene.endATurnInWhichASubagentStopped();
  scene.observe("SessionEnd", { reason: "other" });
  scene.clock.advance(grace);

  expect(scene.host.calls).toEqual([started, "closed first"]);
});

test("an event that changes the status within the grace applies, with no late completion", () => {
  for (const [eventName, fields, status] of [
    ["StopFailure", { error: "rate_limit" }, "failed"],
    ["Notification", { notification_type: "permission_prompt" }, "requires_action"],
    ["PreToolUse", { tool_name: "AskUserQuestion" }, "requires_action"],
  ] as const) {
    const scene = new Scene();
    scene.endATurnInWhichASubagentStopped();
    scene.observe(eventName, fields);

    expect(scene.host.calls).toEqual([started, `${status} first`]);

    scene.clock.advance(grace);

    expect(scene.host.calls).toEqual([started, `${status} first`]);
  }
});

test("an event that changes no status within the grace leaves the completion waiting", () => {
  const scene = new Scene();
  scene.endATurnInWhichASubagentStopped();
  scene.clock.advance(grace / 2);
  scene.observe("Notification", { notification_type: "auth_success" });
  scene.observe("Notification", { notification_type: "idle_prompt" });
  scene.observe("Stop", { background_tasks: [] });

  expect(scene.host.calls).toEqual([started]);

  scene.clock.advance(grace / 2);

  expect(scene.host.calls).toEqual([started, completed]);

  scene.clock.advance(grace);

  expect(scene.host.calls).toEqual([started, completed]);
});
