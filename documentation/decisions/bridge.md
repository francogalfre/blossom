# UniFFI exposes the core

**Status:** accepted

## Context

Swift needs to call Rust and receive state changes. Hand-written C bindings are error-prone and grow with every type.

## Decision

`crates/bridge` is a UniFFI facade built with procedural macros, without a separate interface file. It exposes one object with three operations: start the core, subscribe to state, send an intent. It defines its own FFI records and maps application types to them. The bindings generator is a binary inside the same crate.

The crate is shipped to Xcode as a static library inside an xcframework, built for arm64 and x86_64.

## Consequences

- The FFI surface is small and deliberate. Domain types can change without breaking Swift.
- The bridge holds mapping code that looks repetitive. It is the cost of an explicit boundary.
- Generated Swift is never edited. It is excluded from periphery.
- The universal release build of the core is the slowest step of the pipeline.
