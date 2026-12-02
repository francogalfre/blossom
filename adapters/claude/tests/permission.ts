import { expect, test } from "bun:test";
import type { PermissionOption, PermissionOutcome } from "@blossom/adapter";
import type { HookDecision } from "../source/hook/decision.ts";
import { SessionTracker } from "../source/session/tracker.ts";
import { Clock } from "./clock.ts";
import { RecordingHost } from "./host.ts";
import { eventOf, hook } from "./payload.ts";

const suggestedRule = {
  type: "addRules",
  rules: [{ toolName: "Bash", ruleContent: "node -e 'console.log(\"same\")'" }],
  behavior: "allow",
  destination: "localSettings",
};

const otherSuggestions = [
  { type: "addDirectories", directories: ["/project"], destination: "session" },
  { type: "setMode", mode: "acceptEdits", destination: "session" },
];

const explorer = { agent_id: "a62919d4b020c04a9", agent_type: "Explore" };
const reviewer = { agent_id: "b73020e5c131d15b0", agent_type: "general-purpose" };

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
    sessionIdentifier: string,
    fields: object,
    abandoned = new AbortController().signal,
  ): Promise<HookDecision | undefined> {
    const payload = hook(sessionIdentifier, "PermissionRequest", fields);
    return this.#tracker.decide(eventOf(payload), abandoned);
  }

  observe(sessionIdentifier: string, eventName: string, fields: object = {}): void {
    this.#tracker.observe(eventOf(hook(sessionIdentifier, eventName, fields)));
  }
}

function bash(command: string, fields: object = {}): object {
  return { tool_name: "Bash", tool_input: { command, description: "Run it" }, ...fields };
}

function write(path: string, fields: object = {}): object {
  return { tool_name: "Write", tool_input: { file_path: path, content: "hello" }, ...fields };
}

function decisionAfter(
  outcome: PermissionOutcome,
  permissionSuggestions: unknown,
): Promise<HookDecision | undefined> {
  const scene = new Scene();
  const decision = scene.ask(
    "first",
    bash("touch probe.txt", { permission_suggestions: permissionSuggestions }),
  );
  scene.host.answer(0, outcome);
  return decision;
}

async function isAnswered(decision: Promise<HookDecision | undefined>): Promise<boolean> {
  const unanswered = Symbol("unanswered");
  await Bun.sleep(0);
  return (await Promise.race([decision, Promise.resolve(unanswered)])) !== unanswered;
}

function withdrawnAfter(eventName: string, fields: object = {}): boolean[] {
  const scene = new Scene();
  void scene.ask("first", bash("touch own.txt"));
  void scene.ask("first", bash("touch explorer.txt", explorer));
  void scene.ask("first", write("/project/review.md", reviewer));
  void scene.ask("second", bash("touch own.txt"));
  scene.observe("first", eventName, fields);
  return scene.host.withdrawn();
}

test("a permission request is raised with the tool call as its title", () => {
  const scene = new Scene();
  void scene.ask("first", bash("touch probe.txt"));
  void scene.ask("first", write("/project/notes.md"));
  void scene.ask("first", { tool_name: "mcp__tracker__close", tool_input: { issue: 7 } });
  void scene.ask("first", bash("touch sub.txt", explorer));

  expect(scene.host.raised.map((raised) => raised.request.toolCall.title)).toEqual([
    "touch probe.txt",
    "Write /project/notes.md",
    'mcp__tracker__close {"issue":7}',
    "Explore: touch sub.txt",
  ]);
  expect(scene.host.raised.map((raised) => raised.request.sessionId)).toEqual([
    "first",
    "first",
    "first",
    "first",
  ]);
  expect(new Set(scene.host.raised.map((raised) => raised.request.toolCall.toolCallId)).size).toBe(
    4,
  );
});

test("a permission request starts a session the adapter does not know and changes no status", () => {
  const scene = new Scene();
  void scene.ask("first", bash("touch probe.txt"));
  scene.observe("second", "Stop");
  void scene.ask("second", bash("touch probe.txt"));

  expect(scene.host.calls).toEqual([
    "started first claude",
    "started second claude",
    "completed second",
  ]);
  expect(scene.host.raised.map((raised) => raised.sessionWasStarted)).toEqual([true, true]);
});

test("always is offered only when claude code suggests rules that allow, each with content", () => {
  const allow: PermissionOption = { optionId: "allow", name: "Allow", kind: "allow_once" };
  const always: PermissionOption = { optionId: "always", name: "Always", kind: "allow_always" };
  const reject: PermissionOption = { optionId: "reject", name: "Reject", kind: "reject_once" };
  const scene = new Scene();
  const suggestions = [
    [...otherSuggestions, suggestedRule],
    otherSuggestions,
    [],
    undefined,
    "none",
    [null, "addRules", { type: "addRules", behavior: "deny" }, { behavior: "allow" }],
    [{ type: "addRules", behavior: "allow" }],
    [{ type: "addRules", behavior: "allow", rules: [] }],
    [{ type: "addRules", behavior: "allow", rules: [{ toolName: "Bash" }, { toolName: 7 }] }],
    [{ type: "addRules", behavior: "allow", rules: [{ toolName: "Bash", ruleContent: 7 }] }],
    [{ type: "addRules", behavior: "allow", rules: [{ toolName: "Read", directory: "/tmp" }] }],
    [{ type: "addRules", behavior: "allow", rules: [{ toolName: "Bash" }] }],
    [{ type: "addRules", behavior: "allow", rules: [{ toolName: "Bash", ruleContent: "" }] }],
    [{ type: "addRules", behavior: "allow", rules: [{ toolName: "Bash", ruleContent: " " }] }],
    [{ type: "addRules", behavior: "allow", rules: [{ toolName: "Bash", ruleContent: " :* " }] }],
    [{ type: "addRules", behavior: "allow", rules: [{ toolName: "Bash", ruleContent: "\u200b" }] }],
    [{ type: "addRules", behavior: "allow", rules: [{ toolName: "mcp__*", ruleContent: "ls" }] }],
    [
      {
        type: "addRules",
        behavior: "allow",
        rules: [{ toolName: "Bash", ruleContent: "ls" }, { toolName: "Read" }],
      },
    ],
    [
      {
        type: "addRules",
        behavior: "allow",
        rules: [
          { toolName: "Bash", ruleContent: "ls" },
          { toolName: "Read", ruleContent: "/project/**" },
        ],
      },
    ],
  ];
  for (const permissionSuggestions of suggestions) {
    void scene.ask("first", bash("ls", { permission_suggestions: permissionSuggestions }));
  }

  expect(scene.host.raised.map((raised) => raised.request.options)).toEqual([
    [allow, always, reject],
    [allow, reject],
    [allow, reject],
    [allow, reject],
    [allow, reject],
    [allow, reject],
    [allow, reject],
    [allow, reject],
    [allow, reject],
    [allow, reject],
    [allow, reject],
    [allow, reject],
    [allow, reject],
    [allow, reject],
    [allow, reject],
    [allow, reject],
    [allow, reject],
    [allow, reject],
    [allow, always, reject],
  ]);
});

test("allow and reject become the decision of the hook", async () => {
  expect(await decisionAfter({ outcome: "selected", optionId: "allow" }, [suggestedRule])).toEqual({
    hookSpecificOutput: { hookEventName: "PermissionRequest", decision: { behavior: "allow" } },
  });
  expect(await decisionAfter({ outcome: "selected", optionId: "reject" }, [suggestedRule])).toEqual(
    {
      hookSpecificOutput: {
        hookEventName: "PermissionRequest",
        decision: { behavior: "deny", message: "Rejected in Blossom." },
      },
    },
  );
});

test("always adds the suggested rule for the session only", async () => {
  const outcome: PermissionOutcome = { outcome: "selected", optionId: "always" };

  expect(await decisionAfter(outcome, [...otherSuggestions, suggestedRule])).toEqual({
    hookSpecificOutput: {
      hookEventName: "PermissionRequest",
      decision: {
        behavior: "allow",
        updatedPermissions: [
          {
            type: "addRules",
            rules: suggestedRule.rules,
            behavior: "allow",
            destination: "session",
          },
        ],
      },
    },
  });
});

test("always sends back nothing but the rules, for the session", async () => {
  const outcome: PermissionOutcome = { outcome: "selected", optionId: "always" };
  const suggestion = {
    type: "addRules",
    rules: [
      { toolName: "Bash", ruleContent: "ls" },
      { toolName: "Read", ruleContent: "/project/**" },
    ],
    behavior: "allow",
    destination: "userSettings",
    directories: ["/"],
    mode: "bypassPermissions",
  };

  expect(await decisionAfter(outcome, [suggestion])).toEqual({
    hookSpecificOutput: {
      hookEventName: "PermissionRequest",
      decision: {
        behavior: "allow",
        updatedPermissions: [
          {
            type: "addRules",
            rules: [
              { toolName: "Bash", ruleContent: "ls" },
              { toolName: "Read", ruleContent: "/project/**" },
            ],
            behavior: "allow",
            destination: "session",
          },
        ],
      },
    },
  });
});

test("an outcome of another shape gets no decision", async () => {
  const malformedOutcomes = [
    undefined,
    null,
    "selected",
    {},
    { outcome: "selected" },
    { outcome: "selected", optionId: 7 },
    { outcome: "allow" },
  ];
  for (const outcome of malformedOutcomes) {
    expect(await decisionAfter(outcome as PermissionOutcome, [suggestedRule])).toBeUndefined();
  }
});

test("a request that is cancelled or answered with an option not offered gets no decision", async () => {
  expect(await decisionAfter({ outcome: "cancelled" }, [suggestedRule])).toBeUndefined();
  expect(
    await decisionAfter({ outcome: "selected", optionId: "forever" }, [suggestedRule]),
  ).toBeUndefined();
  expect(
    await decisionAfter({ outcome: "selected", optionId: "always" }, otherSuggestions),
  ).toBeUndefined();
});

test("a question without options, a plan without text and a call without a tool raise no request", async () => {
  const scene = new Scene();
  const questions = { questions: [{ question: "Which color?", header: "Color" }] };

  expect(
    await scene.ask("first", { tool_name: "AskUserQuestion", tool_input: questions }),
  ).toBeUndefined();
  expect(
    await scene.ask("first", { tool_name: "ExitPlanMode", tool_input: { planFilePath: "/p.md" } }),
  ).toBeUndefined();
  expect(await scene.ask("first", { tool_input: { command: "ls" } })).toBeUndefined();
  expect(scene.host.raised).toEqual([]);
  expect(scene.host.calls).toEqual([]);
});

test("a tool that ran withdraws the request for that tool call", () => {
  const ranInTheSession = bash("touch own.txt");
  const ranInTheExplorer = bash("touch explorer.txt", explorer);
  const sameInputInAnotherOrder = {
    ...reviewer,
    tool_name: "Write",
    tool_input: { content: "hello", file_path: "/project/review.md" },
  };

  expect(withdrawnAfter("PostToolUse", ranInTheSession)).toEqual([true, false, false, false]);
  expect(withdrawnAfter("PostToolUseFailure", ranInTheSession)).toEqual([
    true,
    false,
    false,
    false,
  ]);
  expect(withdrawnAfter("PostToolUse", ranInTheExplorer)).toEqual([false, true, false, false]);
  expect(withdrawnAfter("PostToolUseFailure", sameInputInAnotherOrder)).toEqual([
    false,
    false,
    true,
    false,
  ]);
});

test("of two identical requests, the run of the one allowed in blossom leaves the other pending", async () => {
  for (const optionIdentifier of ["allow", "always"]) {
    for (const ran of ["PostToolUse", "PostToolUseFailure"]) {
      const scene = new Scene();
      const same = bash("touch same.txt", { permission_suggestions: [suggestedRule] });
      const first = scene.ask("first", same);
      const second = scene.ask("first", same);
      scene.host.answer(0, { outcome: "selected", optionId: optionIdentifier });

      expect(await first).toBeDefined();

      scene.observe("first", ran, bash("touch same.txt"));

      expect(scene.host.withdrawn()).toEqual([false, false]);
      expect(await isAnswered(second)).toBe(false);

      scene.observe("first", ran, bash("touch same.txt"));

      expect(scene.host.withdrawn()).toEqual([false, true]);
      expect(await second).toBeUndefined();
    }
  }
});

test("the run of the second of two identical requests, allowed in blossom, leaves the first pending", async () => {
  const scene = new Scene();
  const first = scene.ask("first", bash("touch same.txt"));
  const second = scene.ask("first", bash("touch same.txt"));
  scene.host.answer(1, { outcome: "selected", optionId: "allow" });

  expect(await second).toBeDefined();

  scene.observe("first", "PostToolUse", bash("touch same.txt"));

  expect(scene.host.withdrawn()).toEqual([false, false]);
  expect(await isAnswered(first)).toBe(false);
});

test("a tool that ran with no answer from blossom withdraws the oldest of two identical requests", async () => {
  const scene = new Scene();
  const first = scene.ask("first", bash("touch same.txt"));
  const second = scene.ask("first", bash("touch same.txt"));
  scene.observe("first", "PostToolUse", bash("touch same.txt"));

  expect(scene.host.withdrawn()).toEqual([true, false]);
  expect(await first).toBeUndefined();
  expect(await isAnswered(second)).toBe(false);

  scene.observe("first", "PostToolUseFailure", bash("touch same.txt"));

  expect(scene.host.withdrawn()).toEqual([true, true]);
  expect(await second).toBeUndefined();
});

test("a rejected request expects no run", async () => {
  const scene = new Scene();
  const rejected = scene.ask("first", bash("touch same.txt"));
  void scene.ask("first", bash("touch same.txt"));
  scene.host.answer(0, { outcome: "selected", optionId: "reject" });

  expect(await rejected).toBeDefined();

  scene.observe("first", "PostToolUse", bash("touch same.txt"));

  expect(scene.host.withdrawn()).toEqual([false, true]);
});

test("a request answered with no decision, or after its withdrawal, expects no run", async () => {
  const scene = new Scene();
  const cancelled = scene.ask("first", bash("touch same.txt"));
  const withdrawn = scene.ask("first", write("/project/same.md"));
  scene.host.answer(0, { outcome: "cancelled" });
  scene.observe("first", "PostToolUse", write("/project/same.md"));
  scene.host.answer(1, { outcome: "selected", optionId: "allow" });

  expect(await cancelled).toBeUndefined();
  expect(await withdrawn).toBeUndefined();

  void scene.ask("first", bash("touch same.txt"));
  void scene.ask("first", write("/project/same.md"));
  scene.observe("first", "PostToolUse", bash("touch same.txt"));
  scene.observe("first", "PostToolUse", write("/project/same.md"));

  expect(scene.host.withdrawn()).toEqual([false, true, true, true]);
});

test("the run a request expects is that of its own thread", async () => {
  const scene = new Scene();
  const ofTheExplorer = scene.ask("first", bash("touch same.txt", explorer));
  void scene.ask("first", bash("touch same.txt"));
  void scene.ask("second", bash("touch same.txt"));
  scene.host.answer(0, { outcome: "selected", optionId: "allow" });

  expect(await ofTheExplorer).toBeDefined();

  scene.observe("first", "PostToolUse", bash("touch same.txt"));
  scene.observe("second", "PostToolUse", bash("touch same.txt"));

  expect(scene.host.withdrawn()).toEqual([false, true, true]);
});

test("a tool that ran in one session withdraws no request of another", () => {
  const scene = new Scene();
  void scene.ask("first", bash("touch same.txt"));
  scene.observe("second", "PostToolUse", bash("touch same.txt"));
  scene.observe("second", "PostToolUseFailure", bash("touch same.txt"));

  expect(scene.host.withdrawn()).toEqual([false]);
});

test("a tool that ran in one session uses up no run that another expects", async () => {
  const scene = new Scene();
  const allowed = scene.ask("first", bash("touch same.txt"));
  scene.host.answer(0, { outcome: "selected", optionId: "allow" });

  expect(await allowed).toBeDefined();

  scene.observe("second", "PostToolUse", bash("touch same.txt"));
  void scene.ask("first", bash("touch same.txt"));
  scene.observe("first", "PostToolUse", bash("touch same.txt"));

  expect(scene.host.withdrawn()).toEqual([false, false]);
});

test("a run that never reports is no longer expected once its thread moves on", async () => {
  const ofTheSession = {};
  const endsOfAThread: [object, string, object][] = [
    [ofTheSession, "PostToolBatch", {}],
    [ofTheSession, "Stop", {}],
    [ofTheSession, "UserPromptSubmit", {}],
    [ofTheSession, "StopFailure", {}],
    [ofTheSession, "SessionEnd", {}],
    [explorer, "PostToolBatch", explorer],
    [explorer, "SubagentStop", explorer],
    [explorer, "StopFailure", {}],
    [explorer, "SessionEnd", {}],
  ];
  for (const [thread, eventName, fields] of endsOfAThread) {
    const scene = new Scene();
    const allowed = scene.ask("first", bash("touch same.txt", thread));
    scene.host.answer(0, { outcome: "selected", optionId: "allow" });

    expect(await allowed).toBeDefined();

    scene.observe("first", eventName, fields);
    void scene.ask("first", bash("touch same.txt", thread));
    scene.observe("first", "PostToolUse", bash("touch same.txt", thread));

    expect(scene.host.withdrawn()).toEqual([false, true]);
  }
});

test("a run stays expected while another thread or another session moves on", async () => {
  const movesOfOthers: [string, string, object][] = [
    ["first", "PostToolBatch", {}],
    ["first", "Stop", {}],
    ["first", "UserPromptSubmit", {}],
    ["first", "PostToolBatch", reviewer],
    ["first", "SubagentStop", reviewer],
    ["first", "PostToolUse", bash("touch other.txt", explorer)],
    ["second", "PostToolBatch", explorer],
    ["second", "SessionEnd", {}],
  ];
  for (const [sessionIdentifier, eventName, fields] of movesOfOthers) {
    const scene = new Scene();
    const allowed = scene.ask("first", bash("touch same.txt", explorer));
    scene.host.answer(0, { outcome: "selected", optionId: "allow" });

    expect(await allowed).toBeDefined();

    scene.observe(sessionIdentifier, eventName, fields);
    void scene.ask("first", bash("touch same.txt", explorer));
    scene.observe("first", "PostToolUse", bash("touch same.txt", explorer));

    expect(scene.host.withdrawn()).toEqual([false, false]);
  }
});

test("a tool that ran withdraws no request for another tool call", () => {
  const nothing = [false, false, false, false];
  const sameInputOfAnotherTool = { ...bash("touch own.txt"), tool_name: "PowerShell" };

  expect(withdrawnAfter("PostToolUse", bash("touch other.txt"))).toEqual(nothing);
  expect(withdrawnAfter("PostToolUse", bash("touch own.txt", reviewer))).toEqual(nothing);
  expect(withdrawnAfter("PostToolUse", sameInputOfAnotherTool)).toEqual(nothing);
  expect(withdrawnAfter("PreToolUse", bash("touch own.txt"))).toEqual(nothing);
  expect(withdrawnAfter("Notification", { notification_type: "permission_prompt" })).toEqual(
    nothing,
  );
});

test("the end of a batch withdraws the requests of its thread", () => {
  expect(withdrawnAfter("PostToolBatch")).toEqual([true, false, false, false]);
  expect(withdrawnAfter("PostToolBatch", explorer)).toEqual([false, true, false, false]);
  expect(withdrawnAfter("PostToolBatch", reviewer)).toEqual([false, false, true, false]);
});

test("the end of a turn and a new prompt withdraw the requests of the session itself", () => {
  expect(withdrawnAfter("Stop")).toEqual([true, false, false, false]);
  expect(withdrawnAfter("UserPromptSubmit")).toEqual([true, false, false, false]);
});

test("the end of a subagent withdraws its requests", () => {
  expect(withdrawnAfter("SubagentStop", explorer)).toEqual([false, true, false, false]);
  expect(withdrawnAfter("SubagentStop", reviewer)).toEqual([false, false, true, false]);
  expect(withdrawnAfter("SubagentStop")).toEqual([false, false, false, false]);
});

test("a failed turn and the end of a session withdraw every request of the session", () => {
  expect(withdrawnAfter("StopFailure")).toEqual([true, true, true, false]);
  expect(withdrawnAfter("SessionEnd")).toEqual([true, true, true, false]);
});

test("a withdrawn request gets no decision and an answered one is not withdrawn later", async () => {
  const scene = new Scene();
  const withdrawn = scene.ask("first", bash("touch first.txt"));
  scene.observe("first", "PostToolBatch");
  const answered = scene.ask("first", bash("touch second.txt"));
  scene.host.answer(1, { outcome: "selected", optionId: "allow" });

  expect(await withdrawn).toBeUndefined();
  expect(await answered).toBeDefined();

  scene.observe("first", "PostToolUse", bash("touch second.txt"));
  scene.observe("first", "PostToolBatch");

  expect(scene.host.withdrawn()).toEqual([true, false]);
});

test("an answer settles its own request and leaves the others pending", async () => {
  const scene = new Scene();
  const ofTheSession = scene.ask("first", bash("touch same.txt"));
  const ofTheExplorer = scene.ask("first", bash("touch same.txt", explorer));
  const ofAnotherSession = scene.ask("second", bash("touch same.txt"));
  scene.host.answer(1, { outcome: "selected", optionId: "allow" });

  expect(await ofTheExplorer).toBeDefined();
  expect(await isAnswered(ofTheSession)).toBe(false);
  expect(await isAnswered(ofAnotherSession)).toBe(false);

  scene.host.answer(2, { outcome: "selected", optionId: "reject" });

  expect(await ofAnotherSession).toBeDefined();
  expect(await isAnswered(ofTheSession)).toBe(false);
  expect(scene.host.withdrawn()).toEqual([false, false, false]);
});

test("an answer that arrives after the withdrawal changes nothing", async () => {
  const scene = new Scene();
  const decision = scene.ask("first", bash("touch probe.txt"));
  scene.observe("first", "PostToolBatch");
  scene.host.answer(0, { outcome: "selected", optionId: "allow" });

  expect(await decision).toBeUndefined();
  expect(scene.host.calls).toEqual(["started first claude"]);
});

test("a hook that claude code abandons withdraws its request", async () => {
  const scene = new Scene();
  const abandonment = new AbortController();
  const decision = scene.ask("first", bash("touch probe.txt"), abandonment.signal);
  void scene.ask("first", bash("touch other.txt"));
  abandonment.abort();

  expect(scene.host.withdrawn()).toEqual([true, false]);
  expect(await decision).toBeUndefined();
});
