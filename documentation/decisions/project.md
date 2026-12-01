# The Xcode project is generated

**Status:** accepted

## Context

An `.xcodeproj` is an opaque file that conflicts on almost every parallel change. Many contributors working at once would break it daily.

## Decision

`apps/macos/project.yml` is the source. XcodeGen generates the project, and the `Info.plist`, on `bun run generate`. Both are ignored by git.

## Consequences

- Project changes are readable diffs.
- Settings changed in Xcode's interface are lost on the next generate. Change `project.yml`.
- New source files are picked up from their folder; no project edit is needed.
