# Every shape is centered on the notch

**Status:** accepted

## Context

Live was drawn as a longer ear: the notch grew only to the right. Toasts, panels and the command bar are centered. Going from one of them to live, the shape slid sideways. The maintainer saw it in motion and rejected it.

## Decision

Every shape that grows from the notch is centered on it. Live grows to both sides and keeps the height of the menu bar. Toast text is centered as well.

Live first took the same width on both sides, the width of the longer one. With a long activity that left the side of the tile mostly empty, and the maintainer saw that empty stretch twice and rejected it. Each side of live is now as wide as what it holds: the tile on one, the time on the other. The content is still laid out evenly around the notch, so nothing moves when the shape is drawn narrower on one side. Since live stopped drawing the activity, either side can be the wider, so the shape is cut at the outer edge of both.

The idle ear is the one exception: it holds a few tiles and stays on the right, as small as it can be.

## Consequences

- Between any two modes the shape only changes size.
- Live uses only the menu bar its two sides need. Between live and a centered shape both edges move, by different amounts; neither stays still while the other slides, which is what was rejected.
- Live still covers no window. A live row below the notch was rejected for that reason.
- The "needs you" toast lost its trailing hint, which had no place in a centered layout.
