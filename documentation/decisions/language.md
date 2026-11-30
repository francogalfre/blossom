# English only, through a String Catalog

**Status:** accepted

## Context

The app ships in one language now. Adding a second one later is cheap only if no string is hardcoded.

## Decision

The app, the code, the documentation and the commits are in English. Every user-facing string goes through the String Catalog in `apps/macos/resources`.

## Consequences

- Localization later is a translation task, not a refactor.
- Text that comes from an adapter, such as an agent's name, is shown verbatim and is not a catalog string.
- The catalog is empty today because the skeleton shows no text of its own.
