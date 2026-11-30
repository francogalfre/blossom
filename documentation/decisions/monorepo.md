# Bun workspaces and Turborepo drive all three languages

**Status:** accepted

## Context

Rust, Swift and TypeScript each have their own build tool. Contributors and agents need one way to build, check and test everything, in the right order.

## Decision

One monorepo. Bun is the package manager and TypeScript runtime. Turborepo runs the tasks. Every workspace, including each Rust crate and the Swift app, exposes its tasks through a `package.json`. The root `package.json` only delegates to turbo. `scripts/` is a workspace too, for bootstrap and repository-wide checks.

## Consequences

- `bun run lint` means the same thing everywhere.
- Crate dependencies are written twice, in `Cargo.toml` and in `package.json`, so turbo can order and cache tasks.
- The Xcode build and tests are not cached by turbo; Xcode's incremental build is faster than restoring derived data.
- Swift tests run through `xcrun xctest` as a child process. Under turbo, the test runner that `xcodebuild test` spawns could not open the test bundle.
- Never npm, npx, pnpm or yarn.
