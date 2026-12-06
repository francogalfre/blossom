import { describe, expect, test } from "bun:test";

import { findForbiddenCommand } from "../../.claude/hooks/guard.ts";

describe("the guard of commands", () => {
  test.each([
    "npm install",
    "npx oxlint",
    "cd apps/landing && pnpm dev",
    "echo $(yarn bin)",
    "sudo npm i -g something",
    "git push --force origin feat/panel",
    "git push -f",
    "git push --force-with-lease",
    "git rebase main",
    "git pull --rebase origin main",
    "cd blossom && git rebase main",
    "git status\n  git rebase main",
    "(npm install)",
  ])("refuses %s", (command) => {
    expect(findForbiddenCommand(command)).toBeDefined();
  });

  test.each([
    "bun install",
    "bunx oxlint",
    "bun run lint",
    'grep -rn "npx " documentation',
    "cat adapters/codex/README.md | head",
    "git push origin feat/panel",
    "git merge main",
    "git log --oneline -- npm",
    "python3 - <<'EOF'\ns.replace('(npm|npx|pnpm|yarn)', '`git rebase`')\nEOF\necho done",
    'git commit -m "docs(repo): say why git rebase and npm are refused"',
    "grep -E '(npm|yarn)' package.json",
  ])("lets %s run", (command) => {
    expect(findForbiddenCommand(command)).toBeUndefined();
  });
});
