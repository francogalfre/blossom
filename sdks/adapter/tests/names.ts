import { afterAll, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";
import type { Host } from "../source/host.ts";
import type { SessionTerminal } from "../source/protocol/session.ts";
import { SessionNames } from "../source/session/names.ts";
import { titleOfPrompt } from "../source/session/prompt.ts";
import { shortLine } from "../source/text/line.ts";

const root = mkdtempSync(join(tmpdir(), "blossom"));

afterAll(() => {
  rmSync(root, { recursive: true });
});

class NamingHost {
  readonly names: string[] = [];

  nameSession(sessionId: string, title?: string, branch?: string, project?: string): void {
    this.names.push(`${sessionId} title=${title} branch=${branch} project=${project}`);
  }

  reportContext(sessionId: string, context: string[]): void {
    this.names.push(`${sessionId} context=${context.join(",")}`);
  }

  placeSession(sessionId: string, terminal: SessionTerminal): void {
    this.names.push(`${sessionId} in ${terminal.program} ${terminal.device}`);
  }
}

function namesWith(now: () => number = () => 0): { host: NamingHost; names: SessionNames } {
  const host = new NamingHost();
  return { host, names: new SessionNames(host as unknown as Host, now) };
}

function checkout(name: string, branch: string): string {
  const repository = join(root, name);
  mkdirSync(join(repository, ".git"), { recursive: true });
  writeFileSync(join(repository, ".git", "HEAD"), `ref: refs/heads/${branch}\n`);
  return repository;
}

function moveTo(repository: string, branch: string): void {
  writeFileSync(join(repository, ".git", "HEAD"), `ref: refs/heads/${branch}\n`);
}

function worktreeOf(repository: string, name: string, branch: string): string {
  const gitFolder = join(repository, ".git", "worktrees", name);
  mkdirSync(gitFolder, { recursive: true });
  writeFileSync(join(gitFolder, "HEAD"), `ref: refs/heads/${branch}\n`);
  writeFileSync(join(gitFolder, "commondir"), "../..\n");
  const tree = join(root, "trees", name);
  mkdirSync(tree, { recursive: true });
  writeFileSync(join(tree, ".git"), `gitdir: ${gitFolder}\n`);
  return tree;
}

test("a prompt titles the session, the branch rides beside it and the repository is the project", () => {
  const { host, names } = namesWith();
  const repository = checkout("blossom", "plugin/clocks");

  names.observe("first", {
    folder: repository,
    promptTitle: titleOfPrompt("Fix the flaky notch tests\nthey fail"),
  });

  expect(host.names).toEqual([
    "first title=Fix the flaky notch tests branch=plugin/clocks project=blossom",
    "first context=plugin/clocks",
  ]);
});

test("a checkout and a worktree of one repository share the project", () => {
  const { host, names } = namesWith();
  const repository = checkout("shared", "main");
  const tree = worktreeOf(repository, "agent-a92ac00ef9ef63663", "worktree-agent-a92ac00e");

  names.observe("checkout", {
    folder: repository,
    promptTitle: titleOfPrompt("Write the changelog"),
  });
  names.observe("worktree", { folder: tree, promptTitle: titleOfPrompt("Review the reducer") });

  expect(host.names).toEqual([
    "checkout title=Write the changelog branch=main project=shared",
    "checkout context=main",
    "worktree title=Review the reducer branch=worktree-agent-a92ac00e project=shared",
    "worktree context=worktree-agent-a92ac00e",
  ]);
});

test("without a prompt the branch is the title, and the prompt that comes later replaces it", () => {
  const { host, names } = namesWith();
  const repository = checkout("later", "main");

  names.observe("first", { folder: repository });
  names.observe("first", { promptTitle: titleOfPrompt("/clear") });
  names.observe("first", { promptTitle: titleOfPrompt("Add the clocks plugin") });
  names.observe("first", { promptTitle: titleOfPrompt("Now the countdown") });

  expect(host.names).toEqual([
    "first title=main branch=undefined project=later",
    "first title=Add the clocks plugin branch=main project=undefined",
    "first context=main",
  ]);
});

test("a branch that changes is read again after a few seconds, and only a change is sent", () => {
  let now = 0;
  const { host, names } = namesWith(() => now);
  const repository = checkout("moving", "main");

  names.observe("first", { folder: repository, promptTitle: titleOfPrompt("Rename the sessions") });
  moveTo(repository, "adapter/names");
  now = 1000;
  names.observe("first");
  now = 6000;
  names.observe("first");
  now = 12_000;
  names.observe("first");

  expect(host.names).toEqual([
    "first title=Rename the sessions branch=main project=moving",
    "first context=main",
    "first title=undefined branch=adapter/names project=undefined",
    "first context=adapter/names",
  ]);
});

test("a branch that changes before any prompt changes the title", () => {
  let now = 0;
  const { host, names } = namesWith(() => now);
  const repository = checkout("untitled", "main");

  names.observe("first", { folder: repository });
  moveTo(repository, "feature");
  now = 5000;
  names.observe("first");

  expect(host.names).toEqual([
    "first title=main branch=undefined project=untitled",
    "first title=feature branch=undefined project=undefined",
  ]);
});

test("outside a repository the folder titles the session, and is the project of a prompt", () => {
  const { host, names } = namesWith();
  const loose = join(root, "notes");
  mkdirSync(loose, { recursive: true });

  names.observe("first", { folder: loose });
  names.observe("first", { promptTitle: titleOfPrompt("Sort the notes") });

  expect(host.names).toEqual([
    "first title=notes branch=undefined project=undefined",
    "first title=Sort the notes branch=undefined project=notes",
  ]);
});

test("the home folder, a relative folder and no folder give the prompt alone", () => {
  const { host, names } = namesWith();

  names.observe("home", { folder: homedir() });
  names.observe("relative", { folder: "blossom", promptTitle: titleOfPrompt("Plan the release") });
  names.observe("none", { promptTitle: titleOfPrompt("Explain the reducer") });

  expect(host.names).toEqual([
    "relative title=Plan the release branch=undefined project=undefined",
    "none title=Explain the reducer branch=undefined project=undefined",
  ]);
});

test("the first folder of a session stays its folder", () => {
  const { host, names } = namesWith();
  const repository = checkout("fixed", "main");
  const loose = join(root, "elsewhere");
  mkdirSync(loose, { recursive: true });

  names.observe("first", {
    folder: join(repository, "apps"),
    promptTitle: titleOfPrompt("Ship it"),
  });
  names.observe("first", { folder: loose });

  expect(host.names).toEqual([
    "first title=Ship it branch=main project=fixed",
    "first context=main",
  ]);
});

test("a forgotten session is named again from the start", () => {
  const { host, names } = namesWith();

  names.observe("first", { promptTitle: titleOfPrompt("One") });
  names.forget("first");
  names.observe("first", { promptTitle: titleOfPrompt("Two words") });

  expect(host.names).toEqual([
    "first title=One branch=undefined project=undefined",
    "first title=Two words branch=undefined project=undefined",
  ]);
});

test("a session is placed in the terminal a hook found, once for each change and again once forgotten", () => {
  const { host, names } = namesWith();
  const terminal = { device: "/dev/ttys004", program: "Apple_Terminal" };

  names.observe("first", { terminal });
  names.observe("first", { terminal: { ...terminal } });
  names.observe("first");
  names.observe("first", { terminal: { ...terminal, program: "tmux" } });
  names.forget("first");
  names.observe("first", { terminal: { ...terminal, program: "tmux" } });

  expect(host.names).toEqual([
    "first in Apple_Terminal /dev/ttys004",
    "first in tmux /dev/ttys004",
    "first in tmux /dev/ttys004",
  ]);
});

test("a prompt titles with its first line that has a letter, cleaned and cut at a word", () => {
  expect(titleOfPrompt("\n\n```\n{\n  fix the build\n}")).toBe("fix the build");
  expect(titleOfPrompt("  Fix\tthe   notch\r\nand more")).toBe("Fix the notch");
  expect(titleOfPrompt("Fix the \u202enotch\u200b tests\u0007 now")).toBe(
    "Fix the notch tests now",
  );
  expect(titleOfPrompt("Fix\u2028the notch")).toBe("Fix");
  expect(
    titleOfPrompt(
      "Make every session of a coding agent read as what it is about instead of the folder it runs in",
    ),
  ).toBe("Make every session of a coding agent read as what it is…");
  expect(titleOfPrompt(`${"a".repeat(200)} tail`)).toBe(`${"a".repeat(59)}…`);
  expect(titleOfPrompt("👨\u200d👩\u200d👧 family")).toBe("👨\u200d👩\u200d👧 family");
});

test("a command to the agent, a lone path, nothing with a letter and a blank prompt give no title", () => {
  for (const prompt of [
    "/clear",
    "  /compact keep the plan",
    "!rm -rf build",
    "/Users/someone/blossom/notes.md",
    "./source/main.ts",
    "https://example.com/issue/1",
    "{ }\n[ ]\n123",
    "",
    " \n\t ",
  ]) {
    expect(titleOfPrompt(prompt)).toBeUndefined();
  }
});

test("a huge prompt is scanned only at its start", () => {
  expect(titleOfPrompt(`${"\n".repeat(5000)}hidden far away`)).toBeUndefined();
  expect(titleOfPrompt(`Fix the paste\n${"x".repeat(1_000_000)}`)).toBe("Fix the paste");
});

test("a short line drops what acts or hides, keeps joiners and never ends in half a character", () => {
  expect(shortLine("a\u0000b\u001b[31mc\u2066d\u2069", 80)).toBe("a b [31mcd");
  expect(shortLine("\n\t ", 80)).toBeUndefined();
  expect(shortLine("😀".repeat(10), 5)).toBe("😀😀😀😀…");
});
