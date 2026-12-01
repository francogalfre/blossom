# One state, one pure reducer

**Status:** accepted

## Context

Events arrive from several adapter threads and from the user. State spread across objects would need locks everywhere and could not be tested without the system around it.

## Decision

`NotchState` is the single source of truth. It changes only in `reduce(state, event) -> state`, a pure function. User intents enter as events. Views receive projections computed in the application layer, such as `Ear`, never the raw state.

## Consequences

- Every behavior of the notch is testable with plain values.
- Presentation rules that every platform shares, such as "three tiles, then +N", live in the core.
- Observers are notified after the state is released, by one thread at a time and in order. A thread that changes the state while another notifies leaves the newest state for that one to deliver, so a slow observer holds only the thread that notifies, and an observer may call back into the notch. An observer that falls behind sees the newest state, not every state between.
- Rejected: view models that own state in Swift, which would move rules out of the core.
