import { afterAll, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readRepository } from "../source/git/repository.ts";

const root = mkdtempSync(join(tmpdir(), "blossom"));
const hash = "0123456789abcdef0123456789abcdef01234567";

afterAll(() => {
  rmSync(root, { recursive: true });
});

function folder(...parts: string[]): string {
  const path = join(root, ...parts);
  mkdirSync(path, { recursive: true });
  return path;
}

function checkout(name: string, head = "ref: refs/heads/main\n"): string {
  const repository = folder(name);
  folder(name, ".git");
  writeFileSync(join(repository, ".git", "HEAD"), head);
  return repository;
}

function worktree(repository: string, name: string, branch: string): string {
  const gitFolder = folder(repository, ".git", "worktrees", name);
  writeFileSync(join(gitFolder, "HEAD"), `ref: refs/heads/${branch}\n`);
  writeFileSync(join(gitFolder, "commondir"), "../..\n");
  const tree = folder(repository, ".claude", "worktrees", name);
  writeFileSync(join(tree, ".git"), `gitdir: ${gitFolder}\n`);
  return tree;
}

test("a checkout gives the name of its folder and the branch of its head", () => {
  const repository = checkout("blossom", "ref: refs/heads/plugin/clocks\n");

  expect(readRepository(repository)).toEqual({ name: "blossom", branch: "plugin/clocks" });
  expect(readRepository(folder("blossom", "adapters", "claude"))).toEqual({
    name: "blossom",
    branch: "plugin/clocks",
  });
});

test("a linked worktree gives the name of the main repository and its own branch", () => {
  const repository = checkout("main");
  const tree = worktree(repository, "agent-a92ac00ef9ef63663", "adapter/names");

  expect(readRepository(tree)).toEqual({ name: "main", branch: "adapter/names" });
  expect(readRepository(repository)).toEqual({ name: "main", branch: "main" });
});

test("a worktree whose pointer is relative is read from the folder of its pointer", () => {
  const repository = checkout("relative");
  const tree = worktree(repository, "second", "second");
  writeFileSync(join(tree, ".git"), "gitdir: ../../../.git/worktrees/second\n");

  expect(readRepository(tree)).toEqual({ name: "relative", branch: "second" });
});

test("a head that is not on a branch gives the short hash of its commit", () => {
  expect(readRepository(checkout("detached", `${hash}\n`))).toEqual({
    name: "detached",
    branch: "0123456",
  });
});

test("a submodule is named after its own folder", () => {
  const parent = checkout("parent");
  const module = folder("parent", ".git", "modules", "vendor");
  writeFileSync(join(module, "HEAD"), `${hash}\n`);
  const tree = folder("parent", "vendor");
  writeFileSync(join(tree, ".git"), "gitdir: ../.git/modules/vendor\n");

  expect(readRepository(tree)).toEqual({ name: "vendor", branch: "0123456" });
  expect(readRepository(parent)).toEqual({ name: "parent", branch: "main" });
});

test("a folder outside any repository and a relative folder say nothing", () => {
  expect(readRepository(folder("loose", "notes"))).toBeUndefined();
  expect(readRepository("blossom")).toBeUndefined();
  expect(readRepository(join(root, "missing"))).toBeUndefined();
});

test("whatever is odd says nothing instead of failing", () => {
  const cases: [string, (repository: string) => void][] = [
    ["unknown", (repository) => writeFileSync(join(repository, ".git", "HEAD"), "garbage\n")],
    [
      "remote",
      (repository) => writeFileSync(join(repository, ".git", "HEAD"), "ref: refs/tags/v1\n"),
    ],
    [
      "control",
      (repository) =>
        writeFileSync(join(repository, ".git", "HEAD"), "ref: refs/heads/a\u001b[31mb\n"),
    ],
    [
      "reversed",
      (repository) => writeFileSync(join(repository, ".git", "HEAD"), "ref: refs/heads/a\u202eb\n"),
    ],
    [
      "huge",
      (repository) =>
        writeFileSync(join(repository, ".git", "HEAD"), `ref: refs/heads/${"a".repeat(5000)}\n`),
    ],
    ["empty", (repository) => writeFileSync(join(repository, ".git", "HEAD"), "")],
    ["headless", (repository) => rmSync(join(repository, ".git", "HEAD"))],
    [
      "folder",
      (repository) => {
        rmSync(join(repository, ".git", "HEAD"));
        mkdirSync(join(repository, ".git", "HEAD"));
      },
    ],
    [
      "linked",
      (repository) => {
        rmSync(join(repository, ".git", "HEAD"));
        symlinkSync(join(root, "blossom", ".git", "HEAD"), join(repository, ".git", "HEAD"));
      },
    ],
  ];
  for (const [name, spoil] of cases) {
    const repository = checkout(`odd${name}`);
    spoil(repository);
    expect(readRepository(repository)).toBeUndefined();
  }
});

test("a pointer that is not a worktree of its common folder, or not a pointer, says nothing", () => {
  const repository = checkout("pointers");
  const elsewhere = folder("elsewhere", "worktrees", "stray");
  writeFileSync(join(elsewhere, "HEAD"), "ref: refs/heads/main\n");
  writeFileSync(join(elsewhere, "commondir"), "../../../pointers/.git\n");
  const stray = folder("pointers", "stray");
  writeFileSync(join(stray, ".git"), `gitdir: ${elsewhere}\n`);
  const garbage = folder("pointers", "garbage");
  writeFileSync(join(garbage, ".git"), "not a pointer\n");
  const empty = folder("pointers", "empty");
  writeFileSync(join(empty, ".git"), "gitdir: \n");
  const huge = folder("pointers", "huge");
  writeFileSync(join(huge, ".git"), `gitdir: ${"a".repeat(5000)}\n`);
  const nowhere = folder("pointers", "nowhere");
  writeFileSync(join(nowhere, ".git"), "gitdir: /dev/null\n");
  const linked = folder("pointers", "linked");
  symlinkSync(join(repository, ".git"), join(linked, ".git"));

  for (const tree of [stray, garbage, empty, huge, nowhere, linked]) {
    expect(readRepository(tree)).toBeUndefined();
  }
});

test("a repository whose name has a control character says nothing", () => {
  expect(readRepository(checkout("a\u0007b"))).toBeUndefined();
});
