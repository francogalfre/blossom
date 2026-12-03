import { afterAll, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readChanges } from "@blossom/adapter";
import { SessionTracker } from "../source/session/tracker.ts";
import { Clock } from "./clock.ts";
import { RecordingHost } from "./host.ts";
import { eventOf, hook } from "./payload.ts";

const root = realpathSync(mkdtempSync(join(tmpdir(), "blossom")));
const homeBefore = process.env.HOME;
process.env.HOME = join(root, "home");

afterAll(() => {
  process.env.HOME = homeBefore;
  rmSync(root, { recursive: true, force: true });
});

function git(folder: string, ...gitArguments: string[]): void {
  spawnSync(
    Bun.which("git") ?? "git",
    ["-c", "user.name=Test", "-c", "user.email=test@example.com", ...gitArguments],
    { cwd: folder, env: { HOME: root, PATH: "/usr/bin:/bin", GIT_CONFIG_GLOBAL: "/dev/null" } },
  );
}

test("what a session changed is read in the folder its hooks named", async () => {
  const repository = join(root, "blossom");
  mkdirSync(repository, { recursive: true });
  git(repository, "init", "--quiet");
  writeFileSync(join(repository, "reducer.rs"), "one\n");
  git(repository, "add", "--all");
  git(repository, "commit", "--quiet", "--message", "first");
  writeFileSync(join(repository, "reducer.rs"), "one\ntwo\n");
  const tracker = new SessionTracker(
    new RecordingHost(),
    "claude",
    () => true,
    1_000,
    new Clock().runAfter,
  );

  tracker.observe(eventOf(hook("first", "UserPromptSubmit", { cwd: repository, prompt: "Go" })));
  tracker.observe(eventOf(hook("first", "Stop", { cwd: repository })));

  expect(tracker.folderOf("first")).toBe(repository);
  expect(tracker.folderOf("unknown")).toBeUndefined();
  expect(await readChanges(tracker.folderOf("first"))).toEqual({
    files: [{ name: "reducer.rs", change: "modified", added: 1, removed: 0 }],
    unlisted: 0,
    added: 1,
    removed: 0,
  });
  expect(await readChanges(tracker.folderOf("unknown"))).toBeUndefined();
});
