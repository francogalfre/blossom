import { expect, test } from "bun:test";
import {
  type HookDecision,
  type HookEvent,
  HookSessionTracker,
  readHookEvent,
} from "@blossom/adapter";
import { qoderCli } from "../source/agent.ts";
import { RecordingHost } from "./host.ts";

class Scene {
  readonly host = new RecordingHost();
  readonly #tracker = new HookSessionTracker(
    this.host,
    qoderCli,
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
    transcript_path: "/Users/someone/.qoder/projects/blossom/first.jsonl",
    cwd: "/project",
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

test("a command asks in the panel with what it runs, and allow answers with allow", async () => {
  const scene = new Scene();
  const decision = scene.ask("Bash", { command: "rm -rf node_modules" });
  const raised = scene.host.raised[0];

  expect(raised?.request.toolCall).toMatchObject({
    title: "rm -rf node_modules",
    kind: "execute",
    content: [{ type: "content", content: { type: "text", text: "rm -rf node_modules" } }],
  });
  expect(raised?.request.options.map((option) => option.name)).toEqual(["Allow", "Reject"]);
  raised?.answer({ outcome: "selected", optionId: "allow" });
  expect(await decision).toEqual(allowance);
  expect(scene.host.calls).toEqual(["started first qoder"]);
});

test("a write carries its content, an edit only its title, and reject denies with a message", async () => {
  const scene = new Scene();
  const write = scene.ask("Write", { file_path: "/path/to/file.ts", content: "hello" });
  const edit = scene.ask("Edit", {
    file_path: "/path/to/file.ts",
    old_string: "hello",
    new_string: "world",
  });
  const [written, edited] = scene.host.raised;

  expect(written?.request.toolCall).toMatchObject({
    title: "Write /path/to/file.ts",
    kind: "edit",
    content: [{ type: "diff", path: "/path/to/file.ts", oldText: null, newText: "hello" }],
  });
  expect(edited?.request.toolCall.title).toBe("Edit /path/to/file.ts");
  expect(edited?.request.toolCall.content).toBeUndefined();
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

test("a question or a plan raises no request, so qoder cli asks in its terminal", async () => {
  const scene = new Scene();

  expect(await scene.ask("AskUserQuestion", { questions: [] })).toBeUndefined();
  expect(await scene.ask("ExitPlanMode", {})).toBeUndefined();
  expect(scene.host.raised).toEqual([]);
});

test("a request answered in the terminal leaves the panel when its call runs, and one left goes back when the hook gives up", async () => {
  const scene = new Scene();
  const answeredThere = scene.ask("Bash", { command: "ls" });
  const abandonment = new AbortController();
  const leftAlone = scene.ask("Bash", { command: "pwd" }, abandonment.signal);

  scene.observe("PostToolUse", { tool_name: "Bash", tool_input: { command: "ls" } });
  expect(await answeredThere).toBeUndefined();
  abandonment.abort();
  expect(await leftAlone).toBeUndefined();
  expect(scene.host.raised.map((raised) => raised.withdrawal?.aborted)).toEqual([true, true]);
});
