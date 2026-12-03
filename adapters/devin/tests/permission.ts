import { expect, test } from "bun:test";
import { type HookEvent, HookSessionTracker, readHookEvent } from "@blossom/adapter";
import { devinCli } from "../source/agent.ts";
import { dialectOfDevin } from "../source/dialect.ts";
import { RecordingHost } from "./host.ts";

class Scene {
  readonly host = new RecordingHost();
  readonly #tracker = new HookSessionTracker(
    this.host,
    devinCli,
    () => true,
    1_000,
    () => () => {},
  );

  async ask(toolName: string, toolInput: object, abandoned = new AbortController().signal) {
    const decision = await this.#tracker.decide(
      event("PermissionRequest", { tool_name: toolName, tool_input: toolInput }),
      abandoned,
    );
    return decision === undefined ? undefined : dialectOfDevin.answerOf(decision);
  }

  observe(eventName: string, fields: object): void {
    this.#tracker.observe(event(eventName, fields));
  }
}

function event(eventName: string, fields: object): HookEvent {
  const read = readHookEvent(
    { hook_event_name: eventName, session_id: "3f8d1c2a", prompt_id: "b71e9d40", ...fields },
    undefined,
    undefined,
    "/project",
    dialectOfDevin,
  );
  if (read === undefined) {
    throw new Error("not a hook event");
  }
  return read;
}

test("a command asks in the panel with what it runs, and allow answers with approve", async () => {
  const scene = new Scene();
  const decision = scene.ask("exec", { command: "rm -rf node_modules" });
  const raised = scene.host.raised[0];

  expect(raised?.request.toolCall).toMatchObject({
    title: "rm -rf node_modules",
    kind: "execute",
    content: [{ type: "content", content: { type: "text", text: "rm -rf node_modules" } }],
  });
  expect(raised?.request.options.map((option) => option.name)).toEqual(["Allow", "Reject"]);
  raised?.answer({ outcome: "selected", optionId: "allow" });
  expect(await decision).toEqual({ decision: "approve" });
  expect(scene.host.calls).toEqual(["started 3f8d1c2a devin"]);
});

test("the other fields of a command lead its title, an edit carries its title alone, and reject blocks with a reason", async () => {
  const scene = new Scene();
  const command = scene.ask("exec", { command: "npm test", shell_id: "main" });
  const edit = scene.ask("edit", { file_path: "/project/a.ts", old_string: "a", new_string: "b" });
  const [commanded, edited] = scene.host.raised;

  expect(commanded?.request.toolCall.title).toBe('{"shell_id":"main"} npm test');
  expect(edited?.request.toolCall.title).toBe("edit /project/a.ts");
  expect(edited?.request.toolCall.content).toBeUndefined();
  commanded?.answer({ outcome: "selected", optionId: "reject" });
  edited?.answer({ outcome: "cancelled" });
  expect(await command).toEqual({ decision: "block", reason: "Rejected in Blossom." });
  expect(await edit).toBeUndefined();
});

test("a question or a plan raises no request, and a request answered in devin leaves the panel when its call runs", async () => {
  const scene = new Scene();

  expect(await scene.ask("ask_user_question", {})).toBeUndefined();
  expect(await scene.ask("exit_plan_mode", {})).toBeUndefined();
  expect(scene.host.raised).toEqual([]);
  const answeredThere = scene.ask("exec", { command: "ls" });
  scene.observe("PostToolUse", {
    tool_name: "exec",
    tool_input: { command: "ls" },
    tool_response: { success: true, output: "", error: null },
  });
  expect(await answeredThere).toBeUndefined();
  expect(scene.host.raised[0]?.withdrawal?.aborted).toBe(true);
});
