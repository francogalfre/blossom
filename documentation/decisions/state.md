# One state, one pure reducer

**Status:** accepted

## Context

Events arrive from several adapter threads and from the user. State spread across objects would need locks everywhere and could not be tested without the system around it.

## Decision

`NotchState` is the single source of truth. It changes only in `reduce(state, event) -> state`, a pure function. User intents enter as events. Views receive projections computed in the application layer, such as `Ear`, never the raw state.

## Consequences

- Every behavior of the notch is testable with plain values.
- Presentation rules that every platform shares, such as "three tiles, then +N", live in the core.
- Observers are notified while the state is locked, to keep order. An observer must not call back into the notch.
- Rejected: view models that own state in Swift, which would move rules out of the core.
