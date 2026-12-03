import { expect, test } from "bun:test";
import { join } from "node:path";
import { hookTemplate } from "@blossom/adapter";

interface HookConfiguration {
  hooks: {
    enabled: boolean;
    events: Record<
      string,
      { matcher?: string; hooks: { type: string; timeout?: number; args?: unknown }[] }[]
    >;
  };
}

const written = await Bun.file(join(import.meta.dir, "..", "config.json")).text();
const defaultTimeoutOfZcodeInSeconds = 60;

test("the template is the hooks the sdk builds, under the events of zcode and turned on, byte for byte", () => {
  const built = hookTemplate(
    {
      socket: "zcode",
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
      { event: "Stop" },
    ],
  );

  expect(
    `${JSON.stringify({ hooks: { enabled: true, events: JSON.parse(built).hooks } }, null, 2)}\n`,
  ).toBe(written);
});

test("every hook runs in the shell for every tool, and only the permission request has a timeout, below the default of zcode", () => {
  const configuration: HookConfiguration = JSON.parse(written);

  expect(Object.keys(configuration)).toEqual(["hooks"]);
  expect(Object.keys(configuration.hooks)).toEqual(["enabled", "events"]);
  expect(configuration.hooks.enabled).toBe(true);
  for (const [eventName, groups] of Object.entries(configuration.hooks.events)) {
    expect(groups).toHaveLength(1);
    expect(groups[0]?.matcher).toBeUndefined();
    expect(groups[0]?.hooks.map((hook) => hook.type)).toEqual(["command"]);
    expect(groups[0]?.hooks[0]?.args).toBeUndefined();
    expect(groups[0]?.hooks[0]?.timeout === undefined).toBe(eventName !== "PermissionRequest");
  }
  expect(configuration.hooks.events.PermissionRequest?.[0]?.hooks[0]?.timeout).toBeLessThan(
    defaultTimeoutOfZcodeInSeconds,
  );
});
