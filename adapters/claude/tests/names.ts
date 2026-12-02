import { afterAll, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readHookEvent } from "../source/hook/payload.ts";
import { SessionTracker } from "../source/session/tracker.ts";
import { Clock } from "./clock.ts";
import { RecordingHost } from "./host.ts";
import { hook } from "./payload.ts";

const root = mkdtempSync(join(tmpdir(), "blossom"));

afterAll(() => {
  rmSync(root, { recursive: true });
});

test("a session in the checkout and one in a worktree of it share the repository as project", () => {
  const repository = join(root, "blossom");
  mkdirSync(join(repository, ".git"), { recursive: true });
  writeFileSync(join(repository, ".git", "HEAD"), "ref: refs/heads/main\n");
  const gitFolder = join(repository, ".git", "worktrees", "agent-a92ac00ef9ef63663");
  mkdirSync(gitFolder, { recursive: true });
  writeFileSync(join(gitFolder, "HEAD"), "ref: refs/heads/adapter/names\n");
  writeFileSync(join(gitFolder, "commondir"), "../..\n");
  const worktree = join(repository, ".claude", "worktrees", "agent-a92ac00ef9ef63663");
  mkdirSync(worktree, { recursive: true });
  writeFileSync(join(worktree, ".git"), `gitdir: ${gitFolder}\n`);
  const host = new RecordingHost();
  const tracker = new SessionTracker(host, "claude", () => true, 1_000, new Clock().runAfter);

  for (const payload of [
    hook("checkout", "UserPromptSubmit", { cwd: repository, prompt: "Write the changelog" }),
    hook("worktree", "UserPromptSubmit", { cwd: worktree }),
    hook("worktree", "UserPromptSubmit", { prompt: "Name the sessions" }),
  ]) {
    const event = readHookEvent(payload);
    if (event !== undefined) {
      tracker.observe(event);
    }
  }

  expect(host.titles).toEqual([
    "checkout Write the changelog main blossom",
    "worktree adapter/names undefined blossom",
    "worktree Name the sessions adapter/names undefined",
  ]);
  expect(host.work.filter((line) => line.includes(" in "))).toEqual([
    "checkout in main",
    "worktree in adapter/names",
  ]);
});
