import { expect, test } from "bun:test";
import {
  type HookDecision,
  type HookEvent,
  HookSessionTracker,
  readHookEvent,
} from "@blossom/adapter";
import { qwenCode } from "../source/agent.ts";
import { RecordingHost } from "./host.ts";

class Scene {
  readonly host = new RecordingHost();
  readonly #tracker = new HookSessionTracker(
    this.host,
    qwenCode,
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
    session_id: "first",
    transcript_path: "/Users/someone/.qwen/projects/-project/chats/first.jsonl",
    cwd: "/project",
    hook_event_name: eventName,
    timestamp: "2026-12-02T23:38:02.000Z",
    permission_mode: "default",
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

test("a command asks in the panel with what it runs, and allow answers with allow", async () => {
  const scene = new Scene();
  const decision = scene.ask("run_shell_command", { command: "rm -rf node_modules" });
  const raised = scene.host.raised[0];

  expect(raised?.request.toolCall).toMatchObject({
    title: "rm -rf node_modules",
    kind: "execute",
    content: [{ type: "content", content: { type: "text", text: "rm -rf node_modules" } }],
  });
  expect(raised?.request.options.map((option) => option.name)).toEqual(["Allow", "Reject"]);
  raised?.answer({ outcome: "selected", optionId: "allow" });
  expect(await decision).toEqual(allowance);
  expect(scene.host.calls).toEqual(["started first qwen"]);
});

test("the other fields of a command come before it in the title", () => {
  const scene = new Scene();
  void scene.ask("run_shell_command", {
    command: "npm test",
    is_background: false,
    description: "Run the tests",
  });

  expect(scene.host.raised[0]?.request.toolCall.title).toBe('{"is_background":false} npm test');
});

test("a write and an edit carry what they change, and reject denies with a message", async () => {
  const scene = new Scene();
  const write = scene.ask("write_file", { file_path: "/project/a.ts", content: "hello" });
  const edit = scene.ask("edit", {
    file_path: "/project/a.ts",
    old_string: "hello",
    new_string: "world",
    replace_all: false,
  });
  const [written, edited] = scene.host.raised;

  expect(written?.request.toolCall).toMatchObject({
    title: "write_file /project/a.ts",
    kind: "edit",
    content: [{ type: "diff", path: "/project/a.ts", oldText: null, newText: "hello" }],
  });
  expect(edited?.request.toolCall).toMatchObject({
    title: "edit /project/a.ts",
    kind: "edit",
    content: [{ type: "diff", path: "/project/a.ts", oldText: "hello", newText: "world" }],
  });
  written?.answer({ outcome: "selected", optionId: "reject" });
  edited?.answer({ outcome: "cancelled" });
  expect(await write).toEqual({
    hookSpecificOutput: {
      hookEventName: "PermissionRequest",
      decision: { behavior: "deny", message: "Rejected in Blossom." },
    },
  });
  expect(await edit).toBeUndefined();
});

test("a name of claude code, which qwen code takes only in a matcher, carries nothing but its title", () => {
  const scene = new Scene();
  void scene.ask("Bash", { command: "ls" });

  expect(scene.host.raised[0]?.request.toolCall).toEqual({
    toolCallId: expect.any(String),
    title: 'Bash {"command":"ls"}',
  });
});

test("a question or a plan raises no request, so qwen code asks in its terminal", async () => {
  const scene = new Scene();

  expect(await scene.ask("ask_user_question", { questions: [] })).toBeUndefined();
  expect(await scene.ask("exit_plan_mode", { plan: "# Plan" })).toBeUndefined();
  expect(scene.host.raised).toEqual([]);
});

test("a request answered in the terminal leaves the panel when its call runs, and one left goes back when the hook gives up", async () => {
  const scene = new Scene();
  const answeredThere = scene.ask("run_shell_command", { command: "ls" });
  const abandonment = new AbortController();
  const leftAlone = scene.ask("run_shell_command", { command: "pwd" }, abandonment.signal);

  scene.observe("PostToolUse", { tool_name: "run_shell_command", tool_input: { command: "ls" } });
  expect(await answeredThere).toBeUndefined();
  abandonment.abort();
  expect(await leftAlone).toBeUndefined();
  expect(scene.host.raised.map((raised) => raised.withdrawal?.aborted)).toEqual([true, true]);
});
