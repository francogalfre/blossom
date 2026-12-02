import { expect, test } from "bun:test";
import type { HookDecision } from "../source/hook/decision.ts";
import { SessionTracker } from "../source/session/tracker.ts";
import type { TranscriptEnd } from "../source/transcript/end.ts";
import { Clock } from "./clock.ts";
import { RecordingHost } from "./host.ts";
import { eventOf, hook } from "./payload.ts";

interface Look {
  sessionIdentifier: string;
  transcriptPath: string;
  sizeAtTheLastLook: number | undefined;
}

class Scene {
  readonly host = new RecordingHost();
  readonly looks: Look[] = [];
  ends: TranscriptEnd | undefined = { size: 100, endOfTheLastInterruption: undefined };
  #release: () => void = () => undefined;
  #isHeld = false;
  readonly #tracker = new SessionTracker(
    this.host,
    "claude",
    () => true,
    1_000,
    new Clock().runAfter,
  );

  observe(sessionIdentifier: string, eventName: string, fields: object = {}): void {
    this.#tracker.observe(eventOf(hook(sessionIdentifier, eventName, fields)));
  }

  ask(sessionIdentifier: string): Promise<HookDecision | undefined> {
    return this.#tracker.decide(
      eventOf(
        hook(sessionIdentifier, "PermissionRequest", {
          tool_name: "Bash",
          tool_input: { command: "touch probe.txt" },
        }),
      ),
      new AbortController().signal,
    );
  }

  hold(): void {
    this.#isHeld = true;
  }

  release(): void {
    this.#isHeld = false;
    this.#release();
  }

  check(): Promise<void> {
    return this.#tracker.endTurnsTheUserInterrupted(
      async (sessionIdentifier, transcriptPath, sizeAtTheLastLook) => {
        this.looks.push({ sessionIdentifier, transcriptPath, sizeAtTheLastLook });
        if (this.#isHeld) {
          await new Promise<void>((resolve) => {
            this.#release = resolve;
          });
        }
        return this.ends;
      },
    );
  }
}

const interrupted = { size: 120, endOfTheLastInterruption: 110 };

test("a turn the user interrupted ends once a whole check went by without an event", async () => {
  const scene = new Scene();
  scene.observe("first", "UserPromptSubmit");
  scene.observe("first", "PreToolUse", { tool_name: "Bash", tool_use_id: "one" });
  await scene.check();

  expect(scene.looks).toEqual([]);

  scene.ends = interrupted;
  await scene.check();

  expect(scene.looks).toEqual([
    {
      sessionIdentifier: "first",
      transcriptPath: "/transcripts/first.jsonl",
      sizeAtTheLastLook: undefined,
    },
  ]);
  expect(scene.host.calls).toEqual(["started first claude", "completed first"]);
  expect(scene.host.work.at(-1)).toBe("first plans Running a command:failed");
});

test("the size of the last look is handed to the next one", async () => {
  const scene = new Scene();
  scene.observe("first", "UserPromptSubmit");
  await scene.check();
  await scene.check();
  scene.ends = { size: 140, endOfTheLastInterruption: undefined };
  await scene.check();

  expect(scene.looks.map((look) => look.sizeAtTheLastLook)).toEqual([undefined, 100]);
  expect(scene.host.calls).toEqual(["started first claude"]);
});

test("a session that reported since the last check is not looked at", async () => {
  const scene = new Scene();
  scene.ends = interrupted;
  scene.observe("first", "UserPromptSubmit");
  await scene.check();
  scene.observe("first", "PreToolUse", { tool_name: "Read" });
  await scene.check();
  scene.observe("first", "PostToolUse", { tool_name: "Read" });
  await scene.check();

  expect(scene.looks).toEqual([]);
  expect(scene.host.calls).toEqual(["started first claude"]);
});

test("an event that arrives during a look keeps the session working", async () => {
  const scene = new Scene();
  scene.ends = interrupted;
  scene.observe("first", "UserPromptSubmit");
  await scene.check();
  scene.hold();
  const look = scene.check();
  scene.observe("first", "UserPromptSubmit");
  scene.release();
  await look;

  expect(scene.looks).toHaveLength(1);
  expect(scene.host.calls).toEqual(["started first claude"]);
});

test("a session that ends and starts again during a look keeps working", async () => {
  const scene = new Scene();
  scene.ends = interrupted;
  scene.observe("first", "UserPromptSubmit");
  await scene.check();
  scene.hold();
  const look = scene.check();
  scene.observe("first", "SessionEnd");
  scene.observe("first", "UserPromptSubmit");
  scene.release();
  await look;

  expect(scene.host.calls).toEqual([
    "started first claude",
    "closed first",
    "started first claude",
  ]);
});

test("a check does not start while the one before still looks", async () => {
  const scene = new Scene();
  scene.observe("first", "UserPromptSubmit");
  await scene.check();
  scene.hold();
  const look = scene.check();
  await scene.check();
  await scene.check();
  scene.release();
  await look;

  expect(scene.looks).toHaveLength(1);
});

test("the same mark ends a turn once, and a new mark ends the next", async () => {
  const scene = new Scene();
  scene.ends = interrupted;
  scene.observe("first", "UserPromptSubmit");
  await scene.check();
  await scene.check();
  scene.observe("first", "UserPromptSubmit");
  scene.ends = { size: 180, endOfTheLastInterruption: 110 };
  await scene.check();
  await scene.check();

  expect(scene.host.calls).toEqual(["started first claude", "completed first", "working first"]);

  scene.ends = { size: 260, endOfTheLastInterruption: 250 };
  await scene.check();

  expect(scene.host.calls).toEqual([
    "started first claude",
    "completed first",
    "working first",
    "completed first",
  ]);
});

test("a session that is done, or that gave no transcript, is not looked at", async () => {
  const scene = new Scene();
  scene.ends = interrupted;
  scene.observe("first", "UserPromptSubmit");
  scene.observe("first", "Stop");
  scene.observe("second", "UserPromptSubmit", { transcript_path: undefined });
  scene.observe("third", "UserPromptSubmit", { transcript_path: 42 });
  await scene.check();
  await scene.check();

  expect(scene.looks).toEqual([]);
  expect(scene.host.calls).toEqual([
    "started first claude",
    "completed first",
    "started second claude",
    "started third claude",
  ]);
});

test("a transcript that cannot be read is not looked at again until the session reports", async () => {
  const scene = new Scene();
  scene.ends = undefined;
  scene.observe("first", "UserPromptSubmit");
  await scene.check();
  await scene.check();
  await scene.check();

  expect(scene.looks).toHaveLength(1);

  scene.observe("first", "PreToolUse", { tool_name: "Read" });
  await scene.check();
  await scene.check();

  expect(scene.looks).toHaveLength(2);
  expect(scene.host.calls).toEqual(["started first claude"]);
});

test("a turn interrupted while it waits withdraws the request and ends", async () => {
  const scene = new Scene();
  scene.observe("first", "UserPromptSubmit");
  const decision = scene.ask("first");
  scene.observe("first", "Notification", { notification_type: "permission_prompt" });
  await scene.check();
  scene.ends = interrupted;
  await scene.check();

  expect(scene.host.calls).toEqual([
    "started first claude",
    "requires_action first",
    "completed first",
  ]);
  expect(scene.host.withdrawn()).toEqual([true]);
  expect(await decision).toBeUndefined();
});

test("the next prompt after an interrupted turn starts its steps again", async () => {
  const scene = new Scene();
  scene.observe("first", "UserPromptSubmit");
  scene.observe("first", "PreToolUse", { tool_name: "Bash" });
  await scene.check();
  scene.ends = interrupted;
  await scene.check();
  scene.observe("first", "UserPromptSubmit");
  scene.observe("first", "PreToolUse", { tool_name: "Read" });

  expect(scene.host.calls).toEqual(["started first claude", "completed first", "working first"]);
  expect(scene.host.work.at(-1)).toBe("first plans Reading a file:in_progress");
});
