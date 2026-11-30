# Every visual value lives in the theme

**Status:** accepted

## Context

The visual design arrives after the code. Values scattered through views would have to be hunted down one by one.

## Decision

Colors, type, spacing, sizes, radii and motion are tokens in `apps/macos/sources/presentation/theme/`. Views use no literal values. Agent identity colors are the one exception: they arrive as data from the core.

## Consequences

- The final design is applied in one folder.
- A view that needs a new value adds a token first.
- The values are specified in `documentation/design/tokens.md`. Where the theme and that document disagree, the document is right.
