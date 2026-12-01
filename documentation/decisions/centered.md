# Every shape is centered on the notch

**Status:** accepted

## Context

Live was drawn as a longer ear: the notch grew only to the right. Toasts, panels and the command bar are centered. Going from one of them to live, the shape slid sideways. The maintainer saw it in motion and rejected it.

## Decision

Every shape that grows from the notch is centered on it. Live grows to both sides by the same amount and keeps the height of the menu bar. Toast text is centered as well.

The idle ear is the one exception: it holds a few tiles and stays on the right, as small as it can be.

## Consequences

- Between any two modes the shape only changes size.
- Live uses more of the menu bar, since both sides take the width of the longer one.
- Live still covers no window. A live row below the notch was rejected for that reason.
- The "needs you" toast lost its trailing hint, which had no place in a centered layout.
