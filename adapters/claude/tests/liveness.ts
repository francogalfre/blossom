import { expect, test } from "bun:test";
import type { HookDecision } from "../source/hook/decision.ts";
import { processExists } from "../source/session/process.ts";
import { SessionTracker } from "../source/session/tracker.ts";
import { Clock } from "./clock.ts";
import { RecordingHost } from "./host.ts";
import { eventOf, hook } from "./payload.ts";

const firstProcess = 4821;
const secondProcess = 4822;
const touch = { tool_name: "Bash", tool_input: { command: "touch probe.txt" } };

class Scene {
  readonly host = new RecordingHost();
  readonly living = new Set([firstProcess, secondProcess]);
  readonly clock = new Clock();
  readonly #tracker = new SessionTracker(
    this.host,
    "claude",
    (processIdentifier) => this.living.has(processIdentifier),
    1_000,
    this.clock.runAfter,
  );

  observe(
    sessionIdentifier: string,
    eventName: string,
    processIdentifier?: number,
    fields: object = {},
  ): void {
    this.#tracker.observe(eventOf(hook(sessionIdentifier, eventName, fields), processIdentifier));
  }

  ask(sessionIdentifier: string, processIdentifier?: number): Promise<HookDecision | undefined> {
    return this.#tracker.decide(
      eventOf(hook(sessionIdentifier, "PermissionRequest", touch), processIdentifier),
      new AbortController().signal,
    );
  }

  ran(sessionIdentifier: string): void {
    this.#tracker.observe(eventOf(hook(sessionIdentifier, "PostToolUse", touch)));
  }

  check(): void {
    this.#tracker.closeSessionsWhoseProcessIsGone();
  }
}

test("a session whose process is gone is closed once and its request withdrawn", async () => {
  const scene = new Scene();
  scene.observe("first", "UserPromptSubmit", firstProcess);
  const decision = scene.ask("first", firstProcess);
  scene.check();

  expect(scene.host.calls).toEqual(["started first claude"]);
  expect(scene.host.withdrawn()).toEqual([false]);

  scene.living.delete(firstProcess);
  scene.check();
  scene.check();

  expect(scene.host.calls).toEqual(["started first claude", "closed first"]);
  expect(scene.host.withdrawn()).toEqual([true]);
  expect(await decision).toBeUndefined();
});

test("a session whose process lives stays, and so does every other session", () => {
  const scene = new Scene();
  scene.observe("first", "UserPromptSubmit", firstProcess);
  scene.observe("second", "UserPromptSubmit", secondProcess);
  void scene.ask("first", firstProcess);
  void scene.ask("second", secondProcess);
  scene.living.delete(secondProcess);
  scene.check();

  expect(scene.host.calls).toEqual([
    "started first claude",
    "started second claude",
    "closed second",
  ]);
  expect(scene.host.withdrawn()).toEqual([false, true]);
});

test("a session that never named a process stays", () => {
  const scene = new Scene();
  scene.living.clear();
  scene.observe("first", "UserPromptSubmit");
  void scene.ask("first");
  scene.observe("first", "Stop");
  scene.check();

  expect(scene.host.calls).toEqual(["started first claude", "completed first"]);
  expect(scene.host.withdrawn()).toEqual([true]);
});

test("a later event with another process replaces the first", () => {
  const scene = new Scene();
  scene.observe("first", "UserPromptSubmit", firstProcess);
  scene.observe("first", "Stop", secondProcess);
  scene.living.delete(firstProcess);
  scene.check();

  expect(scene.host.calls).toEqual(["started first claude", "completed first"]);

  scene.living.delete(secondProcess);
  scene.check();

  expect(scene.host.calls).toEqual(["started first claude", "completed first", "closed first"]);
});

test("an event that changes no status still replaces the process of its session", () => {
  const scene = new Scene();
  scene.observe("first", "UserPromptSubmit", firstProcess);
  scene.observe("first", "PreToolUse", secondProcess);
  scene.living.delete(firstProcess);
  scene.check();

  expect(scene.host.calls).toEqual(["started first claude"]);

  scene.living.delete(secondProcess);
  scene.check();

  expect(scene.host.calls).toEqual(["started first claude", "closed first"]);
});

test("a question replaces the process of its session", () => {
  const scene = new Scene();
  scene.observe("first", "UserPromptSubmit", firstProcess);
  scene.observe("first", "PreToolUse", secondProcess, { tool_name: "AskUserQuestion" });
  scene.living.delete(firstProcess);
  scene.check();

  expect(scene.host.calls).toEqual(["started first claude", "requires_action first"]);

  scene.living.delete(secondProcess);
  scene.check();

  expect(scene.host.calls).toEqual([
    "started first claude",
    "requires_action first",
    "closed first",
  ]);
});

test("an event that names no process keeps the one the session had", () => {
  const scene = new Scene();
  scene.observe("first", "UserPromptSubmit", firstProcess);
  scene.observe("first", "Stop");
  scene.observe("first", "PreModelSwitch");
  scene.living.delete(firstProcess);
  scene.check();

  expect(scene.host.calls).toEqual(["started first claude", "completed first", "closed first"]);
});

test("a session closed for its process starts again with its next event", () => {
  const scene = new Scene();
  scene.observe("first", "UserPromptSubmit", firstProcess);
  scene.living.delete(firstProcess);
  scene.check();
  scene.observe("first", "UserPromptSubmit", secondProcess);
  scene.check();

  expect(scene.host.calls).toEqual([
    "started first claude",
    "closed first",
    "started first claude",
  ]);
});

test("a session closed for its process expects no run of what was allowed in it", async () => {
  const scene = new Scene();
  const allowed = scene.ask("first", firstProcess);
  scene.host.answer(0, { outcome: "selected", optionId: "allow" });

  expect(await allowed).toBeDefined();

  scene.living.delete(firstProcess);
  scene.check();
  void scene.ask("first", secondProcess);
  scene.ran("first");

  expect(scene.host.withdrawn()).toEqual([false, true]);
});

test("a session closed for its process while its completion waits is not completed later", () => {
  const scene = new Scene();
  scene.observe("first", "UserPromptSubmit", firstProcess);
  scene.observe("first", "SubagentStop", firstProcess, { agent_type: "general-purpose" });
  scene.observe("first", "Stop", firstProcess);
  scene.living.delete(firstProcess);
  scene.check();
  scene.clock.advance(1_000);

  expect(scene.host.calls).toEqual(["started first claude", "closed first"]);
});

test("a process exists until it has ended, also when it belongs to another user", async () => {
  const ended = Bun.spawn(["/usr/bin/true"]);
  await ended.exited;

  expect(processExists(process.pid)).toBe(true);
  expect(processExists(1)).toBe(true);
  expect(processExists(ended.pid)).toBe(false);
});
