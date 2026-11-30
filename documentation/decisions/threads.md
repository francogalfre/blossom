# The core uses threads, not an async runtime

**Status:** accepted

## Context

The core reads lines from a few child processes. An async runtime would add a dependency, a second way of calling every function and a scheduler to reason about.

## Decision

No async runtime in the core. The adapter host uses one operating system thread per adapter. Shared state sits behind one lock.

## Consequences

- Simple code and a small dependency tree.
- One thread per adapter is fine for tens of adapters, not thousands.
- Revisit when the core needs timers, many connections or cancellation. That would replace this decision.
