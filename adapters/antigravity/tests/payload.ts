import { expect, test } from "bun:test";
import { readHookEvent } from "../source/hook/payload.ts";
import { hookBody } from "./body.ts";

const secret = "the prompt of the user";

test("a body gives its session, the event its hook names, its few fields and the process", () => {
  const body = hookBody("first", "PreToolUse", {
    cwd: "/Users/someone/blossom",
    workspacePaths: ["/Users/someone/blossom"],
    transcriptPath: "/Users/someone/.gemini/antigravity-cli/brain/first/transcript.jsonl",
    lastUserInput: secret,
    toolCall: {
      id: "toolu_01",
      name: "run_command",
      args: { CommandLine: "rm -rf the secret folder" },
    },
    stepIdx: 19,
  });

  expect(readHookEvent(body, 4821)).toEqual({
    sessionIdentifier: "first",
    name: "PreToolUse",
    toolName: "run_command",
    toolCallIdentifier: "toolu_01",
    toolLabel: "Running a command",
    folder: "/Users/someone/blossom",
    promptTitle: "the prompt of the user",
    hasFailed: false,
    processIdentifier: 4821,
    terminal: undefined,
  });
  expect(JSON.stringify(readHookEvent(body, 4821))).not.toContain("rm -rf");
});

test("the event is the one the hook names, not one the payload carries", () => {
  const body = {
    event: "PostToolUse",
    payload: { conversationId: "first", hookEventName: "Stop" },
  };

  expect(readHookEvent(body, undefined)?.name).toBe("PostToolUse");
});

test("the first prompt line is the title, and a command to the agent titles nothing", () => {
  const prompt = hookBody("first", "PreInvocation", {
    lastUserInput: "Fix the failing unit test\nwith the whole log pasted below",
  });
  const command = hookBody("first", "PreInvocation", { lastUserInput: "/compact" });

  expect(readHookEvent(prompt, undefined)?.promptTitle).toBe("Fix the failing unit test");
  expect(readHookEvent(command, undefined)?.promptTitle).toBeUndefined();
});

test("without a folder of commands the first workspace is the folder", () => {
  const body = hookBody("first", "PreInvocation", {
    cwd: "",
    workspacePaths: ["/Users/someone/notch", "/Users/someone/blossom"],
  });

  expect(readHookEvent(body, undefined)?.folder).toBe("/Users/someone/notch");
  expect(readHookEvent(hookBody("first", "PreInvocation", { cwd: "" }), undefined)?.folder).toBe(
    undefined,
  );
});

test("a tool that ends with an error, or a loop that stops on one, has failed", () => {
  const failed = hookBody("first", "PostToolUse", {
    toolCall: { id: "toolu_01", name: "run_command", args: {} },
    error: "exit status 1",
  });
  const succeeded = hookBody("first", "PostToolUse", {
    toolCall: { id: "toolu_01", name: "run_command", args: {} },
    error: "",
  });
  const stopped = hookBody("first", "Stop", { terminationReason: "ERROR", fullyIdle: true });
  const finished = hookBody("first", "Stop", {
    terminationReason: "NO_TOOL_CALL",
    error: "",
    fullyIdle: true,
  });

  expect(readHookEvent(failed, undefined)?.hasFailed).toBe(true);
  expect(readHookEvent(succeeded, undefined)?.hasFailed).toBe(false);
  expect(readHookEvent(stopped, undefined)?.hasFailed).toBe(true);
  expect(readHookEvent(finished, undefined)?.hasFailed).toBe(false);
});

test("arguments written as json text are read too, and a field that is wrong is no field", () => {
  const written = hookBody("first", "PreToolUse", {
    toolCall: { name: "edit_file", args: JSON.stringify({ Path: "/a/b/reducer.rs" }) },
  });
  const wrong = hookBody("first", "PreToolUse", {
    toolCall: { id: 7, name: ["run_command"] },
    cwd: "x".repeat(4097),
    workspacePaths: "/Users/someone/blossom",
    lastUserInput: 3,
  });

  expect(readHookEvent(written, undefined)?.toolLabel).toBe("Edit reducer.rs");
  expect(readHookEvent(wrong, undefined)).toMatchObject({
    toolName: undefined,
    toolCallIdentifier: undefined,
    toolLabel: undefined,
    folder: undefined,
    promptTitle: undefined,
  });
});

test("a body without a named event, a payload or a conversation is no event", () => {
  const bodies: unknown[] = [
    null,
    "Stop",
    [],
    { event: "Stop" },
    { payload: { conversationId: "first" } },
    { event: 3, payload: { conversationId: "first" } },
    { event: "Stop", payload: [] },
    { event: "Stop", payload: "first" },
    { event: "Stop", payload: { conversation_id: "first" } },
    { event: "Stop", payload: { conversationId: 1 } },
    hookBody("", "Stop"),
    hookBody("a".repeat(129), "Stop"),
  ];

  for (const body of bodies) {
    expect(readHookEvent(body, undefined)).toBeUndefined();
  }
  expect(readHookEvent(hookBody("a".repeat(128), "Stop"), undefined)).toBeDefined();
});
