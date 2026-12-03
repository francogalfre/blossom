import { expect, test } from "bun:test";
import { join } from "node:path";
import { hookTemplate } from "@blossom/adapter";

interface HookSettings {
  hooks: Record<string, { matcher?: string; hooks: { type: string; timeout?: number }[] }[]>;
}

const written = await Bun.file(join(import.meta.dir, "..", "settings.json")).text();
const longestWaitOfQwenCodeInSeconds = 60;
const firstTimeoutReadAsMilliseconds = 1000;
const variablesQwenCodeExpandsWhenItLoadsTheHooks = /\$(?:(\w+)|\{([^}]+)\})/gu;
const nameOfAVariable = /^\w+$/u;

test("the template is the one the sdk builds, byte for byte", () => {
  expect(
    hookTemplate(
      {
        socket: "qwen",
        guard: "",
        process: "process=${PPID-}; ",
        secondsADecisionIsAwaited: 50,
      },
      [
        { event: "UserPromptSubmit", findsTheTerminal: true },
        { event: "PreToolUse" },
        { event: "PermissionRequest", awaitsADecision: true },
        { event: "PostToolUse" },
        { event: "PostToolUseFailure" },
        { event: "PostToolBatch" },
        { event: "Notification" },
        { event: "SubagentStart" },
        { event: "SubagentStop" },
        { event: "Stop" },
        { event: "StopFailure", isRunOutsideTheAgent: true },
        { event: "SessionEnd" },
      ],
    ),
  ).toBe(written);
});

test("only the permission request has a timeout, read as seconds and ended before qwen code stops waiting", () => {
  const settings: HookSettings = JSON.parse(written);

  for (const [eventName, groups] of Object.entries(settings.hooks)) {
    expect(groups).toHaveLength(1);
    expect(groups[0]?.matcher).toBeUndefined();
    expect(groups[0]?.hooks.map((hook) => hook.type)).toEqual(["command"]);
    expect(groups[0]?.hooks[0]?.timeout === undefined).toBe(eventName !== "PermissionRequest");
  }
  const timeout = settings.hooks.PermissionRequest?.[0]?.hooks[0]?.timeout ?? Infinity;
  expect(timeout).toBeLessThan(longestWaitOfQwenCodeInSeconds);
  expect(timeout).toBeLessThan(firstTimeoutReadAsMilliseconds);
});

test("qwen code can put no variable into a command when it loads it but HOME", () => {
  const settings: HookSettings = JSON.parse(written);
  const commands = Object.values(settings.hooks).flatMap((groups) =>
    groups.flatMap((group) => group.hooks.map((hook) => JSON.stringify(hook))),
  );

  for (const command of commands) {
    const expanded = [...command.matchAll(variablesQwenCodeExpandsWhenItLoadsTheHooks)]
      .map((match) => match[1] ?? match[2] ?? "")
      .filter((name) => nameOfAVariable.test(name));
    expect(expanded).toEqual(["HOME"]);
  }
});
