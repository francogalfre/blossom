# Clean architecture, one module per layer

**Status:** accepted

## Context

Many contributors and their agents edit the code. A rule that depends on discipline alone will be broken.

## Decision

Dependencies point inward: presentation and infrastructure depend on application, which depends on domain. The domain depends on nothing: no I/O, no serialization beyond derives, no async runtime. The application declares ports; infrastructure implements them; one composition root per side wires them. Every layer is its own Rust crate or Swift target.

## Consequences

- An import in the wrong direction fails to compile, in both languages.
- Each boundary uses explicit types. No `serde_json::Value` and no `Any` cross a layer.
- More small crates and targets, and mapping code at the boundaries.
- Rejected: layers as folders inside one crate, which nothing would enforce.
