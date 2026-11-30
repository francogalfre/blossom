# File and folder names are one lowercase word

**Status:** accepted

## Context

Three languages bring three naming habits for files. Mixed styles make paths unpredictable.

## Decision

Every file and folder name is a single lowercase word. Folders carry the context a compound name would: `session/status.rs`, not `session_status.rs`. Types inside files keep their language convention. Identifiers are long and unabbreviated.

The only exceptions are names a tool mandates. The list is in `CLAUDE.md` and in `scripts/naming.ts`.

## Consequences

- A path reads like a sentence and predicts its content.
- More folders, some with one file.
- The check runs on every edit by an agent, in the pre-commit hook and in CI.
- A new tool-mandated name is added to both lists in the same change.
