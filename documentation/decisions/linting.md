# oxlint and oxfmt for TypeScript

**Status:** accepted

## Context

TypeScript needs a linter and a formatter. The repository first used Biome for both.

## Decision

oxlint lints and oxfmt formats TypeScript and JSON. Unused variables and imports are errors. knip covers unused files, exports and dependencies, and `tsc` in strict mode covers types.

## Consequences

- Two fast tools from the same project, with their default configuration file names.
- oxfmt is limited to TypeScript and JSON: Markdown, YAML and TOML are excluded so it does not rewrite them.
- This replaces Biome.
