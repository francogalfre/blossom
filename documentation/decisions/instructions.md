# What a check can see is not written for agents

**Status:** accepted

## Context

`CLAUDE.md` is read whole at the start of every session of an agent, and every skill adds its description. By December 2026 `CLAUDE.md` was 18,630 bytes, and half of it repeated what commitlint, `scripts/naming.ts` and the lints already enforced, or listed the skills that Claude Code lists by itself. Of the fifteen skills, the local sessions of the maintainer had opened only `blossom-conventions`.

## Decision

A rule that a program can check is a check, not a sentence: `scripts/rules.ts` for the code, commitlint for the commits, `scripts/naming.ts` for the names and `.claude/hooks/guard.ts` for the commands an agent runs. `CLAUDE.md` keeps only what no check can see: where a rule belongs, privacy and safety, the design judgments and what done means. A failure an agent repeats becomes a check or a test, not a new sentence.

`find-skills`, `git-guardrails-claude-code`, `macos-auto-update` and `turborepo` were removed: the first and the last only point elsewhere, the guard of git became a hook, and the updates of Sparkle are built.

## Evidence

One real task, rebuilding the CodeBuddy Code adapter from its roadmap with the adapter taken out of the code, ran three times in each of three conditions that differed only in the text: the old `CLAUDE.md` and every skill (A), the pruned `CLAUDE.md` and `blossom-conventions` (B), and five lines of `CLAUDE.md` with no project skill (C). Each run was a fresh repository with one commit, graded by hidden tests of the original adapter (23 points) and, blind, by a different model against the original change (10 points). The rule, written before the runs, kept the larger text only when its median beat the smaller by two points.

| Condition | Scores | Median |
|---|---|---|
| A, 18.6 KB and 15 skills | 31, 30, 31 | 31 |
| B, 6.0 KB and conventions | 30, 33, 33 | 33 |
| C, 0.5 KB, no project skill | 29, 30, 30 | 30 |

The longer text did not help, and the domain text did. The repeated failure, a count of agents written by hand in a Swift test that agents cannot run, was taken out of `apps/macos/tests/roster.swift`; an adapter that leaves out the logo the catalog has for it now fails `scripts/rules.ts`. Three runs per condition is a small sample: the result supports the pruning, it does not measure it precisely.

## Consequences

- A new mechanical rule goes into `scripts/rules.ts` with a test, and only then, if at all, into `CLAUDE.md`.
- A skill is kept while it is used; one that only points elsewhere is removed.
- `apps/landing/AGENTS.md` is written by `next dev` and is not ours to prune.
