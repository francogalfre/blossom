import { expect, test } from "bun:test";
import type { QuestionsOutcome } from "@blossom/adapter";
import type { HookDecision } from "../source/hook/decision.ts";
import { SessionTracker } from "../source/session/tracker.ts";
import { Clock } from "./clock.ts";
import { RecordingHost } from "./host.ts";
import { eventOf, hook } from "./payload.ts";

const database = {
  question: "Which database should I use?",
  header: "Database",
  options: [
    { label: "Postgres", description: "A server" },
    { label: "SQLite", description: "A file" },
    { label: "Ask me later", description: "Decide later" },
  ],
  multiSelect: false,
};

class Scene {
  readonly host = new RecordingHost();
  readonly #tracker = new SessionTracker(
    this.host,
    "claude",
    () => true,
    1_000,
    new Clock().runAfter,
  );

  ask(
    toolInput: unknown,
    abandoned = new AbortController().signal,
  ): Promise<HookDecision | undefined> {
    const payload = hook("first", "PermissionRequest", {
      tool_name: "AskUserQuestion",
      tool_input: toolInput,
    });
    return this.#tracker.decide(eventOf(payload), abandoned);
  }

  observe(eventName: string, fields: object = {}): void {
    this.#tracker.observe(eventOf(hook("first", eventName, fields)));
  }
}

async function isAnswered(decision: Promise<HookDecision | undefined>): Promise<boolean> {
  const unanswered = Symbol("unanswered");
  await Bun.sleep(0);
  return (await Promise.race([decision, Promise.resolve(unanswered)])) !== unanswered;
}

const cache = {
  question: "Which cache should I use?",
  header: "Cache",
  options: [{ label: "Redis" }, { label: "None" }],
};

test("a question of one choice is asked in blossom with its labels in order", () => {
  const scene = new Scene();
  scene.observe("PreToolUse", {
    tool_name: "AskUserQuestion",
    tool_input: { questions: [database] },
  });
  void scene.ask({ questions: [database] });

  expect(scene.host.asked.map((asked) => asked.question)).toEqual([
    {
      sessionId: "first",
      message: "Database",
      questions: [
        {
          question: "Which database should I use?",
          options: [
            { optionId: "1", name: "Postgres" },
            { optionId: "2", name: "SQLite" },
            { optionId: "3", name: "Ask me later" },
          ],
          takesText: true,
        },
      ],
    },
  ]);
  expect(scene.host.raised).toEqual([]);
  expect(scene.host.calls).toEqual(["started first claude", "requires_action first"]);
});

test("a question asked before any other event starts its session", () => {
  const scene = new Scene();
  void scene.ask({ questions: [database] });

  expect(scene.host.asked.map((asked) => asked.sessionWasStarted)).toEqual([true]);
});

test("the answer allows the call with the input claude code sent and the label chosen", async () => {
  const scene = new Scene();
  const input = { questions: [database], metadata: { source: "plan" } };
  const decision = scene.ask(input);

  scene.host.asked[0]?.answer({ outcome: "answered", answers: [{ optionId: "2" }] });

  expect(await decision).toEqual({
    hookSpecificOutput: {
      hookEventName: "PermissionRequest",
      decision: {
        behavior: "allow",
        updatedInput: {
          questions: [database],
          metadata: { source: "plan" },
          answers: { "Which database should I use?": "SQLite" },
        },
      },
    },
  });
});

test("several questions are asked together, and each answer is an option or what was typed", async () => {
  const scene = new Scene();
  const decision = scene.ask({ questions: [database, cache] });

  expect(scene.host.asked.map((asked) => asked.question.message)).toEqual(["Database · Cache"]);
  expect(scene.host.asked[0]?.question.questions.map((asked) => asked.question)).toEqual([
    "Which database should I use?",
    "Which cache should I use?",
  ]);
  scene.host.asked[0]?.answer({
    outcome: "answered",
    answers: [{ optionId: "1" }, { text: "Memcached, on the same host" }],
  });

  expect(await decision).toEqual({
    hookSpecificOutput: {
      hookEventName: "PermissionRequest",
      decision: {
        behavior: "allow",
        updatedInput: {
          questions: [database, cache],
          answers: {
            "Which database should I use?": "Postgres",
            "Which cache should I use?": "Memcached, on the same host",
          },
        },
      },
    },
  });
});

test("questions without a header of each are headed by how many they are", () => {
  const scene = new Scene();
  const { header: _, ...unheaded } = cache;
  void scene.ask({ questions: [database, unheaded] });

  expect(scene.host.asked.map((asked) => asked.question.message)).toEqual(["2 questions"]);
});

test("a question cancelled or answered with an option it did not offer gets no decision", async () => {
  for (const outcome of [
    { outcome: "cancelled" },
    { outcome: "answered", answers: [{ optionId: "4" }] },
    { outcome: "answered", answers: [{ optionId: "0" }] },
    { outcome: "answered", answers: [] },
    { outcome: "answered", answers: [{ optionId: "1" }, { optionId: "2" }] },
  ] satisfies QuestionsOutcome[]) {
    const scene = new Scene();
    const decision = scene.ask({ questions: [database] });
    scene.host.asked[0]?.answer(outcome);

    expect(await decision).toBeUndefined();
  }
});

test("a question blossom cannot ask is left to claude code at once", async () => {
  const unlabeled = { ...database, options: [{ label: "Postgres" }, { description: "A file" }] };
  for (const input of [
    { questions: [database, database] },
    {
      questions: [database, cache, { ...cache, question: "c" }, { ...cache, question: "d" }, cache],
    },
    { questions: [database, { ...cache, multiSelect: true }] },
    { questions: [{ ...database, multiSelect: true }] },
    { questions: [{ ...database, multiSelect: "no" }] },
    { questions: [unlabeled] },
    { questions: [{ ...database, options: "Postgres" }] },
    { questions: [{ ...database, question: 7 }] },
    { questions: [database], answers: { "Which database should I use?": "SQLite" } },
    { questions: [] },
    "Which database?",
  ]) {
    const scene = new Scene();

    expect(await scene.ask(input)).toBeUndefined();
    expect(scene.host.asked).toEqual([]);
    expect(scene.host.raised).toEqual([]);
  }
});

test("a question answered in the terminal is withdrawn at the end of its batch", async () => {
  const scene = new Scene();
  const decision = scene.ask({ questions: [database] });

  scene.observe("PostToolUse", {
    tool_name: "AskUserQuestion",
    tool_input: { questions: [database], answers: { "Which database should I use?": "Postgres" } },
  });
  expect(scene.host.asked.map((asked) => asked.withdrawal?.aborted)).toEqual([false]);

  scene.observe("PostToolBatch");
  expect(scene.host.asked.map((asked) => asked.withdrawal?.aborted)).toEqual([true]);
  expect(await decision).toBeUndefined();
});

test("the run of a question answered in blossom withdraws no other question", async () => {
  const scene = new Scene();
  const answered = scene.ask({ questions: [database] });
  scene.host.asked[0]?.answer({ outcome: "answered", answers: [{ optionId: "1" }] });
  await answered;
  void scene.ask({ questions: [database] });

  scene.observe("PostToolUse", {
    tool_name: "AskUserQuestion",
    tool_input: { questions: [database], answers: { "Which database should I use?": "Postgres" } },
  });
  expect(scene.host.asked.map((asked) => asked.withdrawal?.aborted)).toEqual([false, false]);

  scene.observe("PostToolBatch");
  expect(scene.host.asked.map((asked) => asked.withdrawal?.aborted)).toEqual([false, true]);
});

test("a question that claude code abandons is withdrawn", async () => {
  const scene = new Scene();
  const abandoned = new AbortController();
  const decision = scene.ask({ questions: [database] }, abandoned.signal);

  abandoned.abort();

  expect(scene.host.asked.map((asked) => asked.withdrawal?.aborted)).toEqual([true]);
  expect(await isAnswered(decision)).toBe(true);
  expect(await decision).toBeUndefined();
});
