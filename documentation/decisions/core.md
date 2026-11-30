# Business rules live in a Rust core

**Status:** accepted

## Context

Blossom starts on macOS and will reach Windows and Linux, each with its own native interface. Rules written in Swift would have to be written again twice.

## Decision

Domain, application and infrastructure are Rust crates. Each platform builds a thin native app on top. Nothing in `crates/` may depend on an Apple framework.

## Consequences

- One implementation of every rule, tested once.
- A change that crosses the boundary needs a regenerated binding and a rebuilt xcframework.
- Platform concerns such as windows, screens, fonts and haptics stay outside the core, in each app.
- Rejected: a Swift-only app, which would be faster today and would be rewritten for every other platform.
