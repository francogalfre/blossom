# Write only what is needed now

**Status:** accepted

## Context

Scaffolding invites speculative code: abstractions for a second use that never comes, options that are never set, placeholders for later.

## Decision

Add an abstraction when the second real use appears. Delete whatever becomes unused in the same change. No placeholders, no empty folders, no layers that only forward calls. Tooling enforces it: denied unused code in Rust, cargo-machete, knip and periphery.

## Consequences

- Less code to read, and nothing that lies about being used.
- Folders listed in the planned layout appear only when their first file does.
- A disabled feature cannot exist as unreferenced code. Sparkle is linked and switched off in configuration for that reason.
