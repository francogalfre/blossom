# Lowercase conventional commits, no co-authors

**Status:** accepted

## Context

Many agents commit to the same history. It has to stay uniform and searchable without review of every message.

## Decision

Conventional Commits in English, entirely lowercase, with fixed lists of types and scopes, a header of 72 characters at most and no trailing period. Commits credit only their author: a `Co-Authored-By` trailer is rejected, for people and for agents. commitlint enforces all of it in the `commit-msg` hook.

## Consequences

- A uniform history that tools can parse.
- Scopes mirror the top-level concepts of the repository. A new workspace adds its scope to `commitlint.config.ts` and `CLAUDE.md`.
- Agent tooling that adds attribution by default must be told not to.
