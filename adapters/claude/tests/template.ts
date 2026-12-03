import { expect, test } from "bun:test";
import { join } from "node:path";
import { hookTemplate } from "@blossom/adapter";

test("the template is the one the sdk builds, byte for byte, so connected hooks stay current", async () => {
  const written = await Bun.file(join(import.meta.dir, "..", "settings.json")).text();

  expect(
    hookTemplate(
      {
        socket: "claude",
        guard:
          '/bin/test "${CLAUDE_CODE_ENTRYPOINT-}" = sdk-cli || /bin/test -n "${GROK_HOOK_EVENT-}${DEVIN_PROJECT_DIR-}${TRAE_PROJECT_DIR-}" || ',
        process:
          "case ${CLAUDE_PID-} in ''|*[!0-9]*|???????????*) process=${PPID-};; *) process=${CLAUDE_PID-};; esac; ",
        secondsADecisionIsAwaited: 60,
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
        { event: "StopFailure", ignoresTermination: true },
        { event: "SessionEnd" },
      ],
    ),
  ).toBe(written);
});
