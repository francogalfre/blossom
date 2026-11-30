# Code carries no comments

**Status:** accepted

## Context

Comments drift from the code they describe, and agents produce them in bulk.

## Decision

No comments in code, in any language. Names, types and structure carry the meaning. Code that needs explaining is renamed or restructured. Reasons that do not fit in a name go in the commit body or in this documentation.

## Consequences

- Nothing to keep in sync next to the code.
- Naming carries more weight, which is why abbreviations are banned.
- Non-obvious constraints must be written down here, or they are lost.
- This replaces the earlier rule that comments may explain why.
