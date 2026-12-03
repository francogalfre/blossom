# Design

The visual specification of Blossom. The maintainer approved it; build from it. Rules that never change are in [../product/design.md](../product/design.md), and behavior is in [../product/notch.md](../product/notch.md).

Every number and color here is a theme token. None of them appears as a literal in a view.

| Document | Covers |
|---|---|
| [tokens.md](tokens.md) | Color, type, spacing, sizes, radii, motion |
| [components.md](components.md) | Tile, stack, badge, ring, chip, button, keycap, code, switch, rows |
| [notch.md](notch.md) | Idle, live, toast, hidden and the context menu |
| [panels.md](panels.md) | Peek, request, inbox, detail, command and first launch |
| [settings.md](settings.md) | The settings window |
| [icon.md](icon.md) | The app icon and the in-app mark |
| [logos.md](logos.md) | Where logos appear, where they come from, and the catalog Blossom ships |

## Principles

1. **Everything that grows from the notch is black**, in both themes. It continues the hardware.
2. **Dense, not cramped.** Body text is 12 points and nothing goes below 11.
3. **Lines, not shadows.** Surfaces separate with a hairline or a slightly lighter fill.
4. **Color means something.** Amber, red and green are state. The accent is focus and selection. An agent's colors are its identity. Nothing else is colored.
5. **One primary action per surface**, drawn as the only light button.
6. **Agents show their own logo.** One color, on the color their adapter declares.

## What is not designed

Pipelines and plugins have no product specification, so they have no design. Do not invent one. What is built for them reuses parts of this design, and the values it had to choose are under "Built choices" in [tokens.md](tokens.md); the blocks of a plugin panel are weighed in [../roadmap/blocks.md](../roadmap/blocks.md). The question is specified and drawn in the frame of the request panel; see [panels.md](panels.md).
