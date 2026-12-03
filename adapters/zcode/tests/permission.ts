import { expect, test } from "bun:test";
import {
  type HookDecision,
  type HookEvent,
  HookSessionTracker,
  readHookEvent,
} from "@blossom/adapter";
import { zcode } from "../source/agent.ts";
import { RecordingHost } from "./host.ts";

class Scene {
  readonly host = new RecordingHost();
  readonly #tracker = new HookSessionTracker(
    this.host,
    zcode,
    () => true,
    1_000,
    () => () => {},
  );

  ask(toolName: string, toolInput: object, abandoned = new AbortController().signal) {
    return this.#tracker.decide(
      event("PermissionRequest", { tool_name: toolName, tool_input: toolInput }),
      abandoned,
    );
  }

  observe(eventName: string, fields: object): void {
    this.#tracker.observe(event(eventName, fields));
  }
}

function event(eventName: string, fields: object): HookEvent {
  const read = readHookEvent({
    session_id: "session-123",
    transcript_path: "/tmp/zcode-hook/transcript.jsonl",
    cwd: "/workspace/demo",
    permission_mode: "default",
    hook_event_name: eventName,
    ...fields,
  });
  if (read === undefined) {
    throw new Error("not a hook event");
  }
  return read;
}

const allowance: HookDecision = {
  hookSpecificOutput: { hookEventName: "PermissionRequest", decision: { behavior: "allow" } },
};

test("a write asks in the panel with its content, and allow answers with allow", async () => {
  const scene = new Scene();
  const decision = scene.ask("Write", { file_path: "src/index.ts", content: "hello" });
  const raised = scene.host.raised[0];

  expect(raised?.request.toolCall).toMatchObject({
    title: "Write src/index.ts",
    kind: "edit",
    content: [{ type: "diff", path: "src/index.ts", oldText: null, newText: "hello" }],
  });
  expect(raised?.request.options.map((option) => option.name)).toEqual(["Allow", "Reject"]);
  raised?.answer({ outcome: "selected", optionId: "allow" });
  expect(await decision).toEqual(allowance);
  expect(scene.host.calls).toEqual(["started session-123 zcode"]);
});

test("a tool whose input is not documented carries its title alone, and reject denies with a message", async () => {
  const scene = new Scene();
  const decision = scene.ask("Bash", { command: "rm -rf build" });
  const raised = scene.host.raised[0];

  expect(raised?.request.toolCall.title).toBe('Bash {"command":"rm -rf build"}');
  expect(raised?.request.toolCall.content).toBeUndefined();
  raised?.answer({ outcome: "selected", optionId: "reject" });
  expect(await decision).toEqual({
    hookSpecificOutput: {
      hookEventName: "PermissionRequest",
      decision: { behavior: "deny", message: "Rejected in Blossom." },
    },
  });
});

test("a request answered in zcode leaves the panel when its call runs, and one left goes back when the hook gives up", async () => {
  const scene = new Scene();
  const answeredThere = scene.ask("Write", { file_path: "a.ts", content: "a" });
  const abandonment = new AbortController();
  const leftAlone = scene.ask("Write", { file_path: "b.ts", content: "b" }, abandonment.signal);

  scene.observe("PostToolUse", {
    tool_name: "Write",
    tool_input: { file_path: "a.ts", content: "a" },
  });
  expect(await answeredThere).toBeUndefined();
  abandonment.abort();
  expect(await leftAlone).toBeUndefined();
  expect(scene.host.raised.map((raised) => raised.withdrawal?.aborted)).toEqual([true, true]);
});
