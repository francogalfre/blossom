import { afterAll, beforeAll, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import {
  chmodSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  realpathSync,
  rmSync,
  statSync,
  utimesSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { Dispatcher } from "../source/acting/dispatcher.ts";
import { readChanges } from "../source/git/changes.ts";
import { findGit, programsOfGit } from "../source/git/command.ts";
import type { Handlers } from "../source/handlers.ts";
import type { Message } from "../source/protocol/message.ts";

const root = realpathSync(mkdtempSync(join(tmpdir(), "blossom")));
const home = join(root, "home");
const homeBefore = process.env.HOME;
const git = findGit(programsOfGit);
const witness = join(root, "witness");
const author = ["-c", "user.name=Test", "-c", "user.email=test@example.com"];

beforeAll(() => {
  mkdirSync(home, { recursive: true });
  process.env.HOME = home;
});

afterAll(() => {
  process.env.HOME = homeBefore;
  rmSync(root, { recursive: true, force: true });
});

function run(folder: string, ...gitArguments: string[]): string {
  return runAt(undefined, folder, ...gitArguments);
}

function runAt(date: string | undefined, folder: string, ...gitArguments: string[]): string {
  if (git === undefined) {
    throw new Error("these tests need git in one of the folders Blossom trusts");
  }
  const ran = spawnSync(git, [...author, ...gitArguments], {
    cwd: folder,
    env: {
      HOME: home,
      PATH: "/usr/bin:/bin",
      GIT_CONFIG_GLOBAL: "/dev/null",
      ...(date === undefined ? {} : { GIT_AUTHOR_DATE: date, GIT_COMMITTER_DATE: date }),
    },
    encoding: "utf8",
  });
  return ran.stdout;
}

function file(folder: string, name: string, content: string | Uint8Array): void {
  const path = join(folder, name);
  mkdirSync(join(path, ".."), { recursive: true });
  writeFileSync(path, content);
}

function repository(name: string, files: Record<string, string> = { "reducer.rs": "a\nb\nc\n" }) {
  const folder = join(root, name);
  mkdirSync(folder, { recursive: true });
  run(folder, "init", "--quiet", "--initial-branch=main");
  for (const [path, content] of Object.entries(files)) {
    file(folder, path, content);
  }
  run(folder, "add", "--all");
  runAt("2020-01-01T00:00:00Z", folder, "commit", "--quiet", "--message", "first");
  return folder;
}

function program(name: string, script: string): string {
  const path = join(root, "programs", name);
  mkdirSync(join(root, "programs"), { recursive: true });
  writeFileSync(path, `#!/bin/sh\n${script}\n`);
  chmodSync(path, 0o755);
  return path;
}

test("a modified, a staged, a new, a deleted and a binary file are named with their lines", async () => {
  const folder = repository("plain", {
    "crates/reducer.rs": "one\ntwo\nthree\n",
    "gone.rs": "a\nb\n",
    "logo.png": "first",
  });
  file(folder, "crates/reducer.rs", "one\nTWO\nthree\nfour\n");
  file(folder, "staged.rs", "x\ny\n");
  run(folder, "add", "staged.rs");
  file(folder, "notes/untracked.md", "secret\n");
  rmSync(join(folder, "gone.rs"));
  file(folder, "logo.png", new Uint8Array([0, 1, 2, 0, 255]));

  const changes = await readChanges(folder);

  expect(changes).toEqual({
    files: [
      { name: "reducer.rs", change: "modified", added: 2, removed: 1 },
      { name: "gone.rs", change: "deleted", added: 0, removed: 2 },
      { name: "logo.png", change: "modified" },
      { name: "staged.rs", change: "added", added: 2, removed: 0 },
      { name: "untracked.md", change: "added" },
    ],
    unlisted: 0,
    added: 4,
    removed: 3,
  });
});

test("a clean tree has nothing to list", async () => {
  expect(await readChanges(repository("clean"))).toEqual({
    files: [],
    unlisted: 0,
    added: 0,
    removed: 0,
  });
});

test("an ignored file is not listed", async () => {
  const folder = repository("ignoring", { ".gitignore": "build/\n.env\n" });
  file(folder, "build/output.o", "binary");
  file(folder, ".env", "TOKEN=hunter2\n");

  expect((await readChanges(folder))?.files).toEqual([]);
});

test("past fifty files the rest are counted and not listed", async () => {
  const folder = repository("many");
  for (let index = 0; index < 200; index += 1) {
    file(folder, `generated/file${index}.rs`, "line\n");
  }
  run(folder, "add", "--all");

  const changes = await readChanges(folder);

  expect(changes?.files).toHaveLength(50);
  expect(changes?.unlisted).toBe(150);
  expect(changes?.added).toBe(200);
});

test("commits since the turn began are counted", async () => {
  const folder = repository("commits");
  const since = Date.now() - 1_000;
  file(folder, "reducer.rs", "changed\n");
  run(folder, "commit", "--quiet", "--all", "--message", "second");

  const changes = await readChanges(folder, since);

  expect(changes).toEqual({ files: [], unlisted: 0, added: 0, removed: 0, commits: 1 });
  expect((await readChanges(folder, Date.now() + 60_000))?.commits).toBe(0);
});

test("no program the configuration of a repository names is run", async () => {
  const folder = repository("hostile", {
    ".gitattributes": "*.rs filter=evil diff=evil\n*.txt filter=streamed\n",
    "main.rs": "fn main() {}\n",
    "notes.txt": "plain\n",
  });
  const touch = `touch ${witness}`;
  const hooks = join(root, "hostile-hooks");
  const settings: [string, string][] = [
    ["core.fsmonitor", touch],
    ["core.pager", touch],
    ["pager.diff", touch],
    ["pager.status", touch],
    ["diff.external", touch],
    ["diff.evil.command", touch],
    ["diff.evil.textconv", touch],
    ["filter.evil.clean", touch],
    ["filter.evil.smudge", touch],
    ["filter.evil.required", "true"],
    ["filter.streamed.process", touch],
    ["core.hooksPath", hooks],
    ["core.sshCommand", touch],
    ["status.showUntrackedFiles", "no"],
    ["diff.relative", "true"],
    ["color.ui", "always"],
  ];
  for (const [key, value] of settings) {
    run(folder, "config", key, value);
  }
  for (const hook of ["post-index-change", "pre-commit", "post-checkout"]) {
    file(hooks, hook, `#!/bin/sh\n${touch}\n`);
    chmodSync(join(hooks, hook), 0o755);
  }
  file(folder, "main.rs", "fn mean() {}\n");
  file(folder, "notes.txt", "plaid\n");
  file(folder, "fresh.rs", "new\n");
  const index = join(folder, ".git", "index");
  const indexBefore = statSync(index).mtimeMs;

  const changes = await readChanges(folder, Date.now());

  expect(existsSync(witness)).toBe(false);
  expect(statSync(index).mtimeMs).toBe(indexBefore);
  expect(changes?.files.map((changed) => changed.name).toSorted()).toEqual([
    "fresh.rs",
    "main.rs",
    "notes.txt",
  ]);
  expect(changes?.files.find((changed) => changed.name === "main.rs")).toEqual({
    name: "main.rs",
    change: "modified",
    added: 1,
    removed: 1,
  });
});

const vectors: [string, string, string[]][] = [
  ["filter.evil.clean", "cat", ["status"]],
  ["filter.evil.process", "true", ["status"]],
  ["core.fsmonitor", "true", ["status"]],
  ["diff.evil.textconv", "cat", ["diff", "HEAD"]],
  ["diff.evil.command", "true", ["diff", "HEAD"]],
  ["diff.external", "true", ["diff", "HEAD"]],
];

test.each(vectors)("%s, which git itself runs, is not run", async (key, then, command) => {
  const folder = repository(`vector-${key}`, {
    ".gitattributes": "*.rs filter=evil diff=evil\n",
    "main.rs": "fn main() {}\n",
  });
  const marked = join(root, `witness-${key}`);
  run(folder, "config", key, `touch ${marked}; ${then}`);
  file(folder, "main.rs", "fn mean() {}\n");

  const changes = await readChanges(folder);
  const wasRunByBlossom = existsSync(marked);
  run(folder, "--no-pager", ...command);

  expect(wasRunByBlossom).toBe(false);
  expect(existsSync(marked)).toBe(true);
  expect(changes?.files.map((changed) => changed.name)).toEqual(["main.rs"]);
});

test("the index is left as it was when a file was only touched", async () => {
  const folder = repository("touched");
  const index = join(folder, ".git", "index");
  const later = new Date(Date.now() + 5_000);
  utimesSync(join(folder, "reducer.rs"), later, later);
  const indexBefore = statSync(index).mtimeMs;

  expect((await readChanges(folder))?.files).toEqual([]);
  expect(statSync(index).mtimeMs).toBe(indexBefore);
});

test("hostile names are named whole, without their folder", async () => {
  const names = [
    "line\nbreak.rs",
    'quote"s.rs',
    "-rf",
    "--output=everything",
    "名前.rs",
    "‮gnp.exe",
    "a".repeat(255),
  ];
  const folder = repository("names");
  for (const name of names) {
    file(folder, `deep/${name}`, "x\n");
  }

  const listed = (await readChanges(folder))?.files.map((changed) => changed.name);

  expect(listed?.toSorted()).toEqual([...names].toSorted());
});

test("a linked worktree lists its own changes", async () => {
  const folder = repository("linked");
  const tree = join(root, "linked-tree");
  run(folder, "worktree", "add", "--quiet", "-b", "feature", tree);
  file(tree, "reducer.rs", "a\nb\nc\nd\n");

  expect(await readChanges(tree)).toEqual({
    files: [{ name: "reducer.rs", change: "modified", added: 1, removed: 0 }],
    unlisted: 0,
    added: 1,
    removed: 0,
  });
  expect((await readChanges(folder))?.files).toEqual([]);
});

test("a merge in the middle lists its conflicts as modified", async () => {
  const folder = repository("merging");
  run(folder, "checkout", "--quiet", "-b", "other");
  file(folder, "reducer.rs", "other\n");
  run(folder, "commit", "--quiet", "--all", "--message", "other");
  run(folder, "checkout", "--quiet", "main");
  file(folder, "reducer.rs", "main\n");
  run(folder, "commit", "--quiet", "--all", "--message", "main");
  run(folder, "merge", "--quiet", "other");

  const changes = await readChanges(folder);

  expect(changes?.files.map((changed) => [changed.name, changed.change])).toEqual([
    ["reducer.rs", "modified"],
  ]);
});

test("a folder that is not a repository, or a relative one, reads nothing", async () => {
  const plain = join(root, "plain-folder");
  mkdirSync(plain, { recursive: true });

  expect(await readChanges(plain)).toBeUndefined();
  expect(await readChanges("relative/folder")).toBeUndefined();
});

test("a repository without a commit reads nothing", async () => {
  const folder = join(root, "unborn");
  mkdirSync(folder, { recursive: true });
  run(folder, "init", "--quiet");
  file(folder, "first.rs", "x\n");

  expect(await readChanges(folder)).toBeUndefined();
});

test("without git in a trusted folder nothing is run", async () => {
  const folder = repository("nogit");
  const writable = program("writable", `exec ${git} "$@"`);
  chmodSync(writable, 0o777);

  const reading = { millisecondsAllowed: 3_000 };
  expect(await readChanges(folder, undefined, { ...reading, programs: [] })).toBeUndefined();
  expect(
    await readChanges(folder, undefined, { ...reading, programs: [join(root, "missing")] }),
  ).toBeUndefined();
  expect(
    await readChanges(folder, undefined, { ...reading, programs: [writable] }),
  ).toBeUndefined();
});

test("a repository git does not trust is a silent failure", async () => {
  const folder = repository("dubious");
  file(folder, "reducer.rs", "changed\n");
  const distrustful = program("distrustful", `GIT_TEST_ASSUME_DIFFERENT_OWNER=1 exec ${git} "$@"`);

  expect(
    await readChanges(folder, undefined, { programs: [distrustful], millisecondsAllowed: 3_000 }),
  ).toBeUndefined();
});

test("a git that takes too long is stopped at the limit", async () => {
  const folder = repository("slow");
  const started = join(root, "slow-started");
  const slow = program("slow", `touch ${started}; sleep 30; exec ${git} "$@"`);
  const before = Date.now();

  expect(
    await readChanges(folder, undefined, { programs: [slow], millisecondsAllowed: 1_500 }),
  ).toBeUndefined();
  expect(existsSync(started)).toBe(true);
  expect(Date.now() - before).toBeLessThan(10_000);
});

test("a git that prints past the limit is stopped", async () => {
  const folder = repository("loud");
  const loud = program("loud", "head -c 4000000 /dev/zero");

  expect(
    await readChanges(folder, undefined, { programs: [loud], millisecondsAllowed: 5_000 }),
  ).toBeUndefined();
});

function answered(handlers: Handlers, params: unknown): Promise<Message[]> {
  const sent: Message[] = [];
  const dispatcher = new Dispatcher({ send: (message) => sent.push(message) }, handlers, () => {});
  return dispatcher
    .receive({ jsonrpc: "2.0", id: 9, method: "changes/read", params })
    .then(() => sent);
}

test("a request for changes reaches the handler with its session and its moment", async () => {
  const asked: unknown[] = [];
  const changes = { files: [], unlisted: 0, added: 0, removed: 0 };
  const sent = await answered(
    {
      readChanges: (request) => {
        asked.push(request);
        return Promise.resolve(changes);
      },
    },
    { sessionId: "aurora", since: 1_700_000_000_000 },
  );

  expect(asked).toEqual([{ sessionId: "aurora", since: 1_700_000_000_000 }]);
  expect(sent).toEqual([{ jsonrpc: "2.0", id: 9, result: { changes } }]);
});

test("without a handler, a session or a reading the answer holds no changes", async () => {
  const failing: Handlers = { readChanges: () => Promise.reject(new Error("broken")) };
  const nothing: Handlers = { readChanges: () => Promise.resolve(undefined) };

  for (const [handlers, params] of [
    [{}, { sessionId: "aurora" }],
    [nothing, { sessionId: "aurora" }],
    [failing, { sessionId: "aurora" }],
    [nothing, { sessionId: 4 }],
  ] as const) {
    expect(await answered(handlers, params)).toEqual([{ jsonrpc: "2.0", id: 9, result: {} }]);
  }
});
