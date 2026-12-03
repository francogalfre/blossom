import { expect, test } from "bun:test";
import { join } from "node:path";
import { hookTemplate } from "@blossom/adapter";

interface HookSettings {
  hooks: Record<string, { matcher?: string; hooks: { type: string; timeout?: number }[] }[]>;
}

const written = await Bun.file(join(import.meta.dir, "..", "settings.json")).text();

test("the template is the one the sdk builds, byte for byte", () => {
  expect(
    hookTemplate(
      {
        socket: "qoder",
        guard: '/bin/test -n "${QODER_CWD-}" || ',
        process: "process=${PPID-}; ",
        secondsADecisionIsAwaited: 60,
      },
      [
        { event: "UserPromptSubmit", findsTheTerminal: true },
        { event: "PreToolUse" },
        { event: "PermissionRequest", awaitsADecision: true },
        { event: "PostToolUse" },
        { event: "PostToolUseFailure" },
        { event: "Notification" },
        { event: "SubagentStart" },
        { event: "SubagentStop" },
        { event: "Stop" },
        { event: "StopFailure" },
        { event: "SessionEnd" },
      ],
    ),
  ).toBe(written);
});

test("every hook is a command for every tool, and only the permission request has a timeout, below the default of 600 seconds", () => {
  const settings: HookSettings = JSON.parse(written);

  for (const [eventName, groups] of Object.entries(settings.hooks)) {
    expect(groups).toHaveLength(1);
    expect(groups[0]?.matcher).toBeUndefined();
    expect(groups[0]?.hooks.map((hook) => hook.type)).toEqual(["command"]);
    expect(groups[0]?.hooks[0]?.timeout).toBe(eventName === "PermissionRequest" ? 65 : undefined);
  }
});
