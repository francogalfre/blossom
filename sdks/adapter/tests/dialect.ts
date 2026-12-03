import { afterAll, expect, test } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { allow, deny } from "../source/format/decision.ts";
import type { HookDialect } from "../source/format/dialect.ts";
import type { HookEvent } from "../source/format/event.ts";
import { readHookEvent } from "../source/format/payload.ts";
import { listenForHookEvents } from "../source/format/server.ts";
import { hookTemplate } from "../source/format/template.ts";

const shells = ["/bin/sh", "/bin/bash", "/bin/zsh"];
const root = mkdtempSync("/tmp/blossom");
const answering: HookDialect = {
  isTranscriptRequired: false,
  readsAFailureFromTheResponse: true,
  answerOf: (decision) => ({
    decision: decision.hookSpecificOutput.decision.behavior === "allow" ? "approve" : "block",
  }),
};
const payloadWithoutTranscript = { session_id: "first", hook_event_name: "UserPromptSubmit" };
const [hookWithAFolder] = Object.values(
  JSON.parse(
    hookTemplate(
      {
        socket: "probe",
        guard: "",
        process: "process=${PPID-}; ",
        folder: "PROBE_PROJECT_DIR",
        secondsADecisionIsAwaited: 60,
      },
      [{ event: "PermissionRequest", awaitsADecision: true }],
    ),
  ).hooks as Record<string, { hooks: { command: string }[] }[]>,
).map((groups) => groups[0]?.hooks[0]?.command ?? "");

afterAll(() => {
  rmSync(root, { recursive: true });
});

test("the format of claude code takes a payload only with its transcript, and a dialect may not ask for one", () => {
  expect(readHookEvent(payloadWithoutTranscript)).toBeUndefined();
  expect(
    readHookEvent(payloadWithoutTranscript, 4821, undefined, "/project", answering),
  ).toMatchObject({ sessionIdentifier: "first", workingDirectory: "/project" });
  expect(
    readHookEvent(
      { ...payloadWithoutTranscript, cwd: "/elsewhere" },
      undefined,
      undefined,
      "/project",
      answering,
    )?.workingDirectory,
  ).toBe("/elsewhere");
});

test("a run whose response did not succeed fails only in a dialect that reads it so", () => {
  const run = {
    session_id: "first",
    transcript_path: "/transcript.jsonl",
    hook_event_name: "PostToolUse",
    tool_name: "exec",
    tool_response: { success: false, output: "", error: "exit 1" },
  };

  expect(readHookEvent(run)?.name).toBe("PostToolUse");
  expect(readHookEvent(run, undefined, undefined, undefined, answering)?.name).toBe(
    "PostToolUseFailure",
  );
  expect(
    readHookEvent(
      { ...run, tool_response: { success: true } },
      undefined,
      undefined,
      undefined,
      answering,
    )?.name,
  ).toBe("PostToolUse");
});

test("the hook sends the folder only when it is an absolute path of plain characters, and the dialect shapes the answer, in sh, bash and zsh", async () => {
  const socketPath = join(root, "Library", "Application Support", "Blossom", "probe", "socket");
  const found: HookEvent[] = [];
  let answer = allow();
  const stopListening = await listenForHookEvents(
    "probe",
    {
      observe: () => {},
      decide: (event) => {
        found.push(event);
        return Promise.resolve(answer);
      },
    },
    socketPath,
    5_000,
    answering,
  );
  const folders = [
    "/Users/someone/My Project",
    "relative/folder",
    "/Users/someone/one\nBlossom-Process: 1",
    `/${"a".repeat(1024)}`,
  ];

  for (const shell of shells) {
    for (const folder of folders) {
      found.length = 0;
      const run = Bun.spawn([shell, "-c", hookWithAFolder ?? ""], {
        env: { HOME: root, PROBE_PROJECT_DIR: folder },
        stdin: new Blob([
          JSON.stringify({ ...payloadWithoutTranscript, hook_event_name: "PermissionRequest" }),
        ]),
        stdout: "pipe",
        stderr: "ignore",
      });
      expect(await new Response(run.stdout).text()).toBe('{"decision":"approve"}');
      expect(await run.exited).toBe(0);
      expect(found.map((event) => event.workingDirectory)).toEqual([
        folder === folders[0] ? folder : undefined,
      ]);
    }
  }
  answer = deny("Rejected in Blossom.");
  const run = Bun.spawn(["/bin/sh", "-c", hookWithAFolder ?? ""], {
    env: { HOME: root },
    stdin: new Blob([
      JSON.stringify({ ...payloadWithoutTranscript, hook_event_name: "PermissionRequest" }),
    ]),
    stdout: "pipe",
    stderr: "ignore",
  });
  expect(await new Response(run.stdout).text()).toBe('{"decision":"block"}');
  stopListening();
});

test("a template that names no folder is the one it was", () => {
  const commands = { socket: "probe", guard: "", process: "", secondsADecisionIsAwaited: 60 };

  expect(hookTemplate(commands, [{ event: "Stop" }])).not.toContain("Blossom-Folder");
  expect(hookTemplate({ ...commands, folder: "PROBE_PROJECT_DIR" }, [{ event: "Stop" }])).toContain(
    "Blossom-Folder",
  );
});
