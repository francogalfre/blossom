# The accent marks focus and selection, nothing else

**Status:** accepted

## Context

Amber, red and green already mean state, and each agent brings its own colors. A decorative accent would be a fourth meaning competing for the same few pixels.

## Decision

The accent appears only on keyboard focus, the selected row and the on state of a switch. The user picks it from a short list that never includes amber, red or green. The default is Bloom, `#E0489E`. The app icon keeps its own colors whatever the accent.

## Consequences

- A colored element always answers one of three questions: what state, which agent, where am I.
- Primary buttons are light, not accented.
- A new accent must stay clear of the state colors.
