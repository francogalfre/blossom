# One JSON file lists the adapters

**Status:** accepted

## Context

The core has to know which adapters to launch, and that knowledge must not live in the Swift app.

## Decision

The core reads one JSON file through a port. The app only tells it where the file is: `~/Library/Application Support/Blossom/configuration.json`, or the path in `BLOSSOM_CONFIGURATION`. A missing file is an empty configuration. Adapters start in the folder that contains the file.

## Consequences

- The mock adapter ships its own configuration file, and `bun run dev` points at it.
- JSON needs no new dependency.
- An app launched from Finder does not inherit the shell `PATH`, so commands must be absolute until the core resolves them. This is open work, listed in the roadmap. Since [commands.md](commands.md) the core resolves them.
- The format will change when settings arrive. It is not a public contract yet.
