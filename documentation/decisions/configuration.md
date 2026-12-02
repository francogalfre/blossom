# One JSON file lists the adapters

**Status:** accepted

## Context

The core has to know which adapters to launch, and that knowledge must not live in the Swift app.

## Decision

The core reads one JSON file through a port. The app only tells it where the file is: `~/Library/Application Support/Blossom/configuration.json`, or the path in `BLOSSOM_CONFIGURATION`. A missing file is an empty configuration, and the core writes it with the defaults when it starts, which is how it knows the next launch is not the first; see [introduction.md](introduction.md). Adapters start in the folder that contains the file.

## Consequences

- The mock adapter ships its own configuration file, and `bun run dev` points at it.
- JSON needs no new dependency.
- An app launched from Finder does not inherit the shell `PATH`, so commands had to be absolute until [commands.md](commands.md) gave adapters a longer path.
- An adapter the app includes, or the catalog installed, is named by the identifier of its package, never by a path; see [packages.md](packages.md).
- The format will change when settings arrive. It is not a public contract yet.
- What belongs to the Mac rather than to the user, today the record of the catalog, lives in `state.json` next to the file, so the file can be kept in a repository of dotfiles through a symbolic link; see [../roadmap/dotfiles.md](../roadmap/dotfiles.md).
