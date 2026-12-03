import { expect, test } from "bun:test";
import type { PermissionOutcome } from "@blossom/adapter";
import type { HookDecision } from "../source/hook/decision.ts";
import { SessionTracker } from "../source/session/tracker.ts";
import { Clock } from "./clock.ts";
import { RecordingHost } from "./host.ts";
import { eventOf, hook, modelRequest } from "./payload.ts";

const shellCommand = hook("first", "PermissionRequest", {
  tool_name: "Bash",
  tool_input: { command: "touch probe.txt", description: "Create the probe file" },
});

function openScene(processExists: (processIdentifier: number) => boolean = () => true): {
  host: RecordingHost;
  tracker: SessionTracker;
} {
  const host = new RecordingHost();
  const tracker = new SessionTracker(host, "codex", processExists, 65_000, new Clock().runAfter);
  return { host, tracker };
}

function decide(
  tracker: SessionTracker,
  payload: object,
  abandoned = new AbortController().signal,
): Promise<HookDecision | undefined> {
  return tracker.decide(eventOf(payload, 4821), abandoned);
}

test("a permission request starts its session, shows the command and offers allow and reject", async () => {
  const { host, tracker } = openScene();
  void decide(tracker, shellCommand);
  await Bun.sleep(0);

  expect(host.calls).toEqual(["started first codex"]);
  expect(host.raised[0]?.sessionWasStarted).toBe(true);
  expect(host.raised[0]?.request.sessionId).toBe("first");
  expect(host.raised[0]?.request.toolCall.title).toBe("touch probe.txt");
  expect(host.raised[0]?.request.options).toEqual([
    { optionId: "allow", name: "Allow", kind: "allow_once" },
    { optionId: "reject", name: "Reject", kind: "reject_once" },
  ]);
});

test("each answer becomes the decision codex reads, and anything else becomes none", async () => {
  const answers: [PermissionOutcome | object, HookDecision | undefined][] = [
    [
      { outcome: "selected", optionId: "allow" },
      {
        hookSpecificOutput: { hookEventName: "PermissionRequest", decision: { behavior: "allow" } },
      },
    ],
    [
      { outcome: "selected", optionId: "reject" },
      {
        hookSpecificOutput: {
          hookEventName: "PermissionRequest",
          decision: { behavior: "deny", message: "Rejected in Blossom." },
        },
      },
    ],
    [{ outcome: "cancelled" }, undefined],
    [{ outcome: "selected", optionId: "always" }, undefined],
    [{ unexpected: true }, undefined],
  ];
  for (const [outcome, expected] of answers) {
    const { host, tracker } = openScene();
    const decision = decide(tracker, shellCommand);
    await Bun.sleep(0);
    host.raised[0]?.answer(outcome as PermissionOutcome);

    expect(await decision).toEqual(expected);
    expect(host.calls).toEqual(["started first codex"]);
  }
});

test("a request whose hook gives up is withdrawn and the session waits for codex's own approval", async () => {
  const { host, tracker } = openScene();
  const hookConnection = new AbortController();
  const decision = decide(tracker, shellCommand, hookConnection.signal);
  await Bun.sleep(0);
  hookConnection.abort();

  expect(await decision).toBeUndefined();
  expect(host.withdrawn()).toEqual([true]);
  expect(host.calls).toEqual(["started first codex", "requires_action first"]);

  tracker.observe(eventOf(hook("first", "PostToolUse", { tool_name: "Bash", tool_input: {} })));

  expect(host.calls.at(-1)).toBe("working first");
});

test("a session that waits for codex's own approval works again when the model is asked again", async () => {
  const { host, tracker } = openScene();
  const hookConnection = new AbortController();
  const decision = decide(tracker, shellCommand, hookConnection.signal);
  await Bun.sleep(0);
  hookConnection.abort();
  await decision;
  tracker.observe(eventOf(modelRequest("first", "PreModelRequest")));

  expect(host.calls).toEqual(["started first codex", "requires_action first", "working first"]);
});

test("a request that blossom cancels gets no decision and leaves the status alone", async () => {
  const { host, tracker } = openScene();
  const decision = decide(tracker, shellCommand);
  await Bun.sleep(0);
  host.answer(0, { outcome: "cancelled" });

  expect(await decision).toBeUndefined();
  expect(host.calls).toEqual(["started first codex"]);
});

test("an interrupted turn or an ended session withdraws the requests it leaves behind", async () => {
  for (const ending of [hook("first", "Interrupt"), hook("first", "SessionEnd")]) {
    const { host, tracker } = openScene();
    const decision = decide(tracker, shellCommand);
    await Bun.sleep(0);
    tracker.observe(eventOf(ending));

    expect(await decision).toBeUndefined();
    expect(host.withdrawn()).toEqual([true]);
  }
});

test("a subagent that stops withdraws its own requests and no other", async () => {
  const { host, tracker } = openScene();
  void decide(tracker, shellCommand);
  void decide(
    tracker,
    hook("first", "PermissionRequest", {
      agent_id: "helper",
      agent_type: "explorer",
      tool_name: "Bash",
      tool_input: { command: "touch sub.txt" },
    }),
  );
  await Bun.sleep(0);
  tracker.observe(
    eventOf(hook("first", "SubagentStop", { agent_id: "helper", agent_type: "explorer" })),
  );

  expect(host.raised[1]?.request.toolCall.title).toBe("explorer: touch sub.txt");
  expect(host.withdrawn()).toEqual([false, true]);
});

test("an interrupt leaves the requests of a subagent pending, and another session's too", async () => {
  const { host, tracker } = openScene();
  void decide(
    tracker,
    hook("first", "PermissionRequest", {
      agent_id: "helper",
      agent_type: "explorer",
      tool_name: "Bash",
      tool_input: { command: "touch sub.txt" },
    }),
  );
  void decide(tracker, hook("second", "PermissionRequest", { tool_name: "Bash", tool_input: {} }));
  await Bun.sleep(0);
  tracker.observe(eventOf(hook("first", "Interrupt")));

  expect(host.withdrawn()).toEqual([false, false]);
});

test("a session whose process is gone withdraws its requests", async () => {
  const { host, tracker } = openScene(() => false);
  const decision = decide(tracker, shellCommand);
  await Bun.sleep(0);
  tracker.closeSessionsWhoseProcessIsGone();

  expect(await decision).toBeUndefined();
  expect(host.withdrawn()).toEqual([true]);
  expect(host.calls).toEqual(["started first codex", "closed first"]);
});

test("a permission request without a tool raises nothing and starts no session", async () => {
  const { host, tracker } = openScene();

  expect(
    await decide(tracker, hook("first", "PermissionRequest", { tool_input: {} })),
  ).toBeUndefined();
  expect(host.raised).toEqual([]);
  expect(host.calls).toEqual([]);
});

test("a command and a patch carry what they would do, and any other call only its title", async () => {
  const patch = [
    "*** Begin Patch",
    "*** Update File: /project/source/reducer.rs",
    "@@ fn advance(",
    "     let next = state.next();",
    "-    next",
    "+    next.settled()",
    "@@",
    "-old tail",
    "+new tail",
    "*** End of File",
    "*** Add File: notes.md",
    "+# Notes",
    "+",
    "+Done.",
    "*** End Patch",
  ].join("\n");
  const { host, tracker } = openScene();
  void decide(tracker, shellCommand);
  void decide(
    tracker,
    hook("first", "PermissionRequest", {
      tool_name: "apply_patch",
      tool_input: { command: patch },
    }),
  );
  void decide(
    tracker,
    hook("first", "PermissionRequest", {
      tool_name: "mcp__files__write",
      tool_input: { command: "touch probe.txt" },
    }),
  );
  await Bun.sleep(0);

  expect(host.raised.map(({ request }) => request.toolCall.kind)).toEqual([
    "execute",
    "edit",
    undefined,
  ]);
  expect(host.raised.map(({ request }) => request.toolCall.content)).toEqual([
    [{ type: "content", content: { type: "text", text: "touch probe.txt" } }],
    [
      {
        type: "diff",
        path: "/project/source/reducer.rs",
        oldText: "    let next = state.next();\n    next",
        newText: "    let next = state.next();\n    next.settled()",
      },
      {
        type: "diff",
        path: "/project/source/reducer.rs",
        oldText: "old tail",
        newText: "new tail",
      },
      { type: "diff", path: "notes.md", oldText: null, newText: "# Notes\n\nDone.\n" },
    ],
    undefined,
  ]);
});

test("a patch that deletes or moves a file, or that is not one, carries nothing but its title", async () => {
  const patches = [
    "*** Begin Patch\n*** Delete File: old.md\n*** End Patch",
    "*** Begin Patch\n*** Update File: a.md\n*** Move to: b.md\n@@\n-a\n+b\n*** End Patch",
    "*** Begin Patch\n*** Update File: a.md\n@@\n-a\n+b\n*** Delete File: c.md\n*** End Patch",
    "*** Begin Patch\n*** Update File: a.md\n@@\n~a\n*** End Patch",
    "*** Begin Patch\n*** Update File: a.md\n@@\n a\n*** End Patch",
    "*** Begin Patch\n*** Add File: a.md\n*** End Patch",
    "*** Begin Patch\n*** End Patch",
    "--- a/a.md\n+++ b/a.md\n@@ -1 +1 @@\n-a\n+b",
  ];
  const { host, tracker } = openScene();
  for (const patch of patches) {
    void decide(
      tracker,
      hook("first", "PermissionRequest", {
        tool_name: "apply_patch",
        tool_input: { command: patch },
      }),
    );
  }
  void decide(
    tracker,
    hook("first", "PermissionRequest", { tool_name: "apply_patch", tool_input: { patch: "x" } }),
  );
  await Bun.sleep(0);

  expect(host.raised).toHaveLength(patches.length + 1);
  for (const { request } of host.raised) {
    expect(request.toolCall.kind).toBeUndefined();
    expect(request.toolCall.content).toBeUndefined();
  }
});
