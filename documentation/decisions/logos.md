# A logo is a one-color shape, sent or named

**Status:** accepted

## Context

Users recognize an agent by its logo. Blossom draws things that external programs send, and it must work for a private agent as well as for a famous one.

## Decision

A logo is path data for a 24 by 24 box, drawn in one color inside the agent's tile. A manifest either carries the path or names a logo from the catalog Blossom ships. Without either, the tile shows initials. Adapters and plugins use the same field. The catalog holds shapes only; the colors of an agent always come from its manifest. A plugin manifest has no colors, so every plugin tile takes one neutral pair of the theme for now; that choice is provisional, for the maintainer to confirm, and listed in [Provisional decisions](../roadmap/README.md#provisional-decisions).

## Consequences

- Accepting only a shape means there is nothing to load, run or fetch.
- A logo in several colors cannot be shown. At 12 points it would be noise next to the badge.
- A logo enters the catalog only when its license allows shipping it. Otherwise its adapter sends it. The maintainer made one exception, Codex, whose logo ships although OpenAI's terms are no more open than those of the logos left out; [../trademarks.md](../trademarks.md) has the terms.
- Rejected: whole SVG files, image files, and full-color logos.
