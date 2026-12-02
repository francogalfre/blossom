import { expect, test } from "bun:test";
import type { SessionTerminal } from "@blossom/adapter";
import type { HookDecision } from "../source/hook/decision.ts";
import { SessionTracker } from "../source/session/tracker.ts";
import { Clock } from "./clock.ts";
import { RecordingHost } from "./host.ts";
import { eventOf, hook } from "./payload.ts";

const plan = "## Refactor the reducer\n\n1. Split `advance`.\n2. Run the tests.";
const planInput = { plan, planFilePath: "/Users/you/.claude/plans/refactor.md" };

class Scene {
  readonly host = new RecordingHost();
  readonly #tracker = new SessionTracker(
    this.host,
    "claude",
    () => true,
    1_000,
    new Clock().runAfter,
  );

  ask(fields: object): Promise<HookDecision | undefined> {
    const payload = hook("first", "PermissionRequest", fields);
    return this.#tracker.decide(eventOf(payload), new AbortController().signal);
  }

  prompt(terminal: SessionTerminal | undefined): void {
    const payload = hook("first", "UserPromptSubmit", { prompt: "Refactor the reducer" });
    this.#tracker.observe(eventOf(payload, undefined, terminal));
  }
}

test("a plan is asked as a request that would switch the mode, with its markdown", () => {
  const scene = new Scene();
  void scene.ask({ tool_name: "ExitPlanMode", tool_input: planInput });

  const [raised] = scene.host.raised;
  expect(raised?.request.toolCall).toMatchObject({
    title: "Leave plan mode and start on this plan",
    kind: "switch_mode",
    content: [{ type: "content", content: { type: "text", text: plan } }],
  });
  expect(raised?.request.options).toEqual([
    { optionId: "approve", name: "Approve", kind: "allow_once" },
    { optionId: "keep", name: "Keep planning", kind: "reject_once", takesNote: true },
  ]);
  expect(raised?.sessionWasStarted).toBe(true);
});

test("approving a plan allows the call with the input claude code sent", async () => {
  const scene = new Scene();
  const decision = scene.ask({ tool_name: "ExitPlanMode", tool_input: planInput });

  scene.host.answer(0, { outcome: "selected", optionId: "approve" });

  expect(await decision).toEqual({
    hookSpecificOutput: {
      hookEventName: "PermissionRequest",
      decision: { behavior: "allow", updatedInput: planInput },
    },
  });
});

test("keeping on planning denies the call with the note typed for the agent, or a plain one", async () => {
  const noted = new Scene();
  const withANote = noted.ask({ tool_name: "ExitPlanMode", tool_input: planInput });
  noted.host.answer(0, { outcome: "selected", optionId: "keep", note: "Keep the tests in Rust" });
  const plain = new Scene();
  const withoutANote = plain.ask({ tool_name: "ExitPlanMode", tool_input: planInput });
  plain.host.answer(0, { outcome: "selected", optionId: "keep" });
  const cancelled = new Scene();
  const unanswered = cancelled.ask({ tool_name: "ExitPlanMode", tool_input: planInput });
  cancelled.host.answer(0, { outcome: "cancelled" });

  expect(await withANote).toEqual({
    hookSpecificOutput: {
      hookEventName: "PermissionRequest",
      decision: { behavior: "deny", message: "Keep the tests in Rust" },
    },
  });
  expect(await withoutANote).toEqual({
    hookSpecificOutput: {
      hookEventName: "PermissionRequest",
      decision: {
        behavior: "deny",
        message: "Keep planning: the plan was not approved in Blossom.",
      },
    },
  });
  expect(await unanswered).toBeUndefined();
});

test("an edit, a write and a command say what they would do", () => {
  const scene = new Scene();
  void scene.ask({
    tool_name: "Edit",
    tool_input: { file_path: "/project/main.rs", old_string: "a", new_string: "b" },
  });
  void scene.ask({
    tool_name: "Write",
    tool_input: { file_path: "/project/new.rs", content: "fn main() {}" },
  });
  void scene.ask({ tool_name: "Bash", tool_input: { command: "cargo test" } });
  void scene.ask({ tool_name: "Read", tool_input: { file_path: "/project/main.rs" } });
  void scene.ask({ tool_name: "Edit", tool_input: { file_path: "/project/main.rs" } });

  expect(
    scene.host.raised.map(({ request }) => {
      const { kind, content } = request.toolCall;
      return { kind, content };
    }),
  ).toEqual([
    {
      kind: "edit",
      content: [{ type: "diff", path: "/project/main.rs", oldText: "a", newText: "b" }],
    },
    {
      kind: "edit",
      content: [{ type: "diff", path: "/project/new.rs", oldText: null, newText: "fn main() {}" }],
    },
    {
      kind: "execute",
      content: [{ type: "content", content: { type: "text", text: "cargo test" } }],
    },
    { kind: undefined, content: undefined },
    { kind: undefined, content: undefined },
  ]);
});

test("a session is placed in its terminal when the hook of a prompt finds one, once for each change", () => {
  const scene = new Scene();
  const terminal = { device: "/dev/ttys004", program: "Apple_Terminal" };

  scene.prompt(terminal);
  scene.prompt({ ...terminal });
  scene.prompt(undefined);
  scene.prompt({ ...terminal, program: "tmux" });

  expect(scene.host.places).toEqual([
    "first in Apple_Terminal /dev/ttys004",
    "first in tmux /dev/ttys004",
  ]);
});
