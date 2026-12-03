import { expect, test } from "bun:test";
import { SessionTracker } from "../source/session/tracker.ts";
import { Clock } from "./clock.ts";
import { RecordingHost } from "./host.ts";
import { eventOf, hook, modelRequest } from "./payload.ts";

interface Scene {
  host: RecordingHost;
  tracker: SessionTracker;
  clock: Clock;
  liveProcesses: Set<number>;
}

const millisecondsAFailureWaits = 65_000;

function openScene(): Scene {
  const host = new RecordingHost();
  const clock = new Clock();
  const liveProcesses = new Set<number>();
  const tracker = new SessionTracker(
    host,
    "codex",
    (processIdentifier) => liveProcesses.has(processIdentifier),
    millisecondsAFailureWaits,
    clock.runAfter,
  );
  return { host, tracker, clock, liveProcesses };
}

function observe(scene: Scene, ...payloads: object[]): void {
  for (const payload of payloads) {
    scene.tracker.observe(eventOf(payload));
  }
}

test("a session appears with its first prompt and is done when its turn stops", () => {
  const scene = openScene();
  observe(
    scene,
    hook("first", "SessionStart", { source: "startup" }),
    hook("first", "UserPromptSubmit", { prompt: "hi" }),
    modelRequest("first", "PreModelRequest"),
    modelRequest("first", "PostModelRequest"),
    hook("first", "Stop", { stop_hook_active: false, last_assistant_message: "hello" }),
  );

  expect(scene.host.calls).toEqual(["started first codex", "completed first"]);
});

test("the next prompt makes a done session work again, and the end of the session closes it", () => {
  const scene = openScene();
  observe(
    scene,
    hook("first", "UserPromptSubmit"),
    hook("first", "Stop"),
    hook("first", "UserPromptSubmit"),
    hook("first", "SessionEnd", { reason: "other" }),
  );

  expect(scene.host.calls).toEqual([
    "started first codex",
    "completed first",
    "working first",
    "closed first",
  ]);
});

test("a session that only opened and closed never appears", () => {
  const scene = openScene();
  observe(
    scene,
    hook("first", "SessionStart", { source: "startup" }),
    hook("first", "SessionEnd", { reason: "other" }),
  );

  expect(scene.host.calls).toEqual([]);
});

test("tools, subagents and a model request of the turn keep a session working", () => {
  const scene = openScene();
  observe(scene, hook("first", "UserPromptSubmit"), hook("first", "Stop"));
  for (const payload of [
    hook("first", "PreToolUse", { tool_name: "Bash", tool_use_id: "call-1", tool_input: {} }),
    hook("first", "PostToolUse", { tool_name: "Bash", tool_use_id: "call-1", tool_input: {} }),
    hook("first", "SubagentStart", { agent_id: "helper", agent_type: "explorer" }),
    hook("first", "SubagentStop", { agent_id: "helper", agent_type: "explorer" }),
    modelRequest("first", "PreModelRequest"),
  ]) {
    observe(scene, hook("first", "Stop"), payload);
  }

  expect(scene.host.calls.filter((call) => call === "working first")).toHaveLength(5);
});

test("a model request starts no session and changes nothing outside a turn", () => {
  const scene = openScene();
  observe(
    scene,
    modelRequest("first", "PreModelRequest"),
    modelRequest("first", "PostModelRequest", { status: "failed", error: "stream error" }),
    hook("second", "UserPromptSubmit"),
    hook("second", "Stop"),
    modelRequest("second", "PreModelRequest", { kind: "foreground_compaction" }),
    modelRequest("second", "PreModelRequest", { agent_id: "helper", agent_type: "explorer" }),
  );
  scene.clock.advance(millisecondsAFailureWaits);

  expect(scene.host.calls).toEqual(["started second codex", "completed second"]);
});

test("a question to the user makes the session wait until it goes on", () => {
  const scene = openScene();
  observe(
    scene,
    hook("first", "UserPromptSubmit"),
    hook("first", "PreToolUse", { tool_name: "request_user_input", tool_input: {} }),
    hook("first", "PostToolUse", { tool_name: "request_user_input", tool_input: {} }),
  );

  expect(scene.host.calls).toEqual([
    "started first codex",
    "requires_action first",
    "working first",
  ]);
});

test("an interrupted turn is done", () => {
  const scene = openScene();
  observe(scene, hook("first", "UserPromptSubmit"), hook("first", "Interrupt"));

  expect(scene.host.calls).toEqual(["started first codex", "completed first"]);
});

test("two sessions keep their own status", () => {
  const scene = openScene();
  observe(
    scene,
    hook("first", "UserPromptSubmit"),
    hook("second", "UserPromptSubmit"),
    hook("first", "Stop"),
    hook("second", "SessionEnd"),
  );

  expect(scene.host.calls).toEqual([
    "started first codex",
    "started second codex",
    "completed first",
    "closed second",
  ]);
});

test("a hook of a subagent belongs to the session that started it", () => {
  const scene = openScene();
  observe(
    scene,
    hook("first", "SubagentStart", { agent_id: "helper", agent_type: "explorer" }),
    hook("first", "PreToolUse", { agent_id: "helper", agent_type: "explorer", tool_name: "Bash" }),
  );

  expect(scene.host.calls).toEqual(["started first codex"]);
});

test("an event of a kind the adapter does not know changes nothing", () => {
  const scene = openScene();
  observe(
    scene,
    hook("first", "PreCompact", { trigger: "manual" }),
    hook("first", "UserPromptSubmit"),
    hook("first", "PostCompact", { trigger: "auto" }),
    hook("first", "SomethingNew"),
  );

  expect(scene.host.calls).toEqual(["started first codex"]);
});

test("a session whose process is gone is closed, and one whose process lives is kept", () => {
  const scene = openScene();
  scene.liveProcesses.add(4821);
  scene.tracker.observe(eventOf(hook("first", "UserPromptSubmit"), 4821));
  scene.tracker.observe(eventOf(hook("second", "UserPromptSubmit"), 4822));
  scene.tracker.observe(eventOf(hook("third", "UserPromptSubmit")));
  scene.tracker.closeSessionsWhoseProcessIsGone();

  expect(scene.host.calls).toEqual([
    "started first codex",
    "started second codex",
    "started third codex",
    "closed second",
  ]);
});

test("an event that names no process keeps the process the session had", () => {
  const scene = openScene();
  scene.tracker.observe(eventOf(hook("first", "UserPromptSubmit"), 4821));
  scene.tracker.observe(eventOf(hook("first", "Stop")));
  scene.tracker.closeSessionsWhoseProcessIsGone();

  expect(scene.host.calls).toEqual(["started first codex", "completed first", "closed first"]);
});

test("a session is named after its first prompt and its folder, not after a subagent", () => {
  const scene = openScene();
  observe(
    scene,
    hook("first", "SessionStart", { source: "startup", cwd: "/projects/blossom" }),
    hook("first", "UserPromptSubmit", {
      cwd: "/projects/blossom",
      prompt: "/review",
    }),
    hook("first", "PreToolUse", {
      cwd: "/projects/elsewhere",
      agent_id: "subagent",
      agent_type: "worker",
      tool_name: "Bash",
    }),
    hook("first", "UserPromptSubmit", { prompt: "Make the \u202etests pass\nfirst of all" }),
    hook("second", "UserPromptSubmit", { cwd: 7, prompt: "Explain the reducer" }),
  );

  expect(scene.host.titles).toEqual([
    "first blossom undefined undefined",
    "first Make the tests pass undefined blossom",
    "second Explain the reducer undefined undefined",
  ]);
});

test("a session is placed in the terminal the hook of its prompt found", () => {
  const scene = openScene();
  const terminal = { device: "/dev/ttys004", program: "Apple_Terminal" };

  scene.tracker.observe(eventOf(hook("first", "SessionStart"), undefined, terminal));
  scene.tracker.observe(
    eventOf(hook("first", "UserPromptSubmit", { prompt: "hi" }), 4821, terminal),
  );
  scene.tracker.observe(eventOf(hook("first", "PreToolUse", { tool_name: "Bash" }), 4821));

  expect(scene.host.places).toEqual(["first in Apple_Terminal /dev/ttys004"]);
});
