# A request opens its panel by itself

**Status:** accepted

## Context

The specification said two things about a request that arrives. The table of mode changes and the design of the request panel said the panel opens at once, by itself. The toast section said a toast for "needs you" comes first and becomes the panel only when the pointer reaches it. The toast forced the choice, and the maintainer made it.

## Decision

When a request arrives its whole panel opens by itself, without taking the keyboard. A toast is not the step before it, and a request raises no toast of its own.

Keys still arm only after a hover or a click, as [keys.md](keys.md) says.

## Consequences

- An agent that waits on the user is answered one step sooner.
- A panel 380 wide opens over the user's work without being asked. [focus.md](focus.md) keeps that safe: it takes no key and no click until the pointer moves into it.
- The toast for "needs you" is left for a session that waits without a request, and it leaves after its time like the others. No request raises one: a request that arrives while the request panel is open is named in its waiting row, and one that arrives while peek, detail or the context menu is open gets its panel when that one closes, the first of them that is still pending. This part is provisional, for the maintainer to confirm; it is listed in [Provisional decisions](../roadmap/README.md#provisional-decisions).
- Rejected: a toast that waits for the pointer before it becomes the panel.
