# Adapters are packages, and the app brings the runtime that runs them

**Status:** accepted. The maintainer chose the shape: the app includes the official adapters as packages, the signed catalog serves the same packages, and a command the user writes stays possible. The choice of runtime below was measured and is provisional, for the maintainer to confirm, in [Provisional decisions](../roadmap/README.md#provisional-decisions).

## Context

Every adapter of this repository was TypeScript that a configuration started with `bun run source/main.ts` from a clone. Someone who installs Blossom has neither Bun nor the clone, so no adapter could start for them. Adapters are meant to be pieces, as plugins are: some come with Blossom, some will come from the signed catalog, and a user keeps bringing their own program.

## Decision

**An adapter of Blossom is a package.** One file of JavaScript, the adapter bundled with what it imports; a manifest that names the size and SHA-256 of every file; and the templates of the hooks it asks a tool to install. The SHA-256 of the manifest is the digest of the package. The format, the folders and how one is chosen are in [../architecture/adapters.md](../architecture/adapters.md).

**The app brings the runtime.** `Blossom.app/Contents/Helpers/bun` is the executable of the Bun that `package.json` pins, copied by the build from the Bun that runs it, which must be that version, and signed with the app. Every package runs in it. Nothing is downloaded for it beyond what the package manager already put on the machine.

**One loader for every origin.** The packages the app includes live in `Contents/Resources/adapters`; the ones the catalog installs, in `adapters` next to the configuration file. The core reads both the same way each time it launches an adapter, and the higher version wins, the included one on a tie. The configuration names a package by its identifier, never by a path into the app, which moves and is replaced by updates.

**A command still works.** An entry with `command` and `arguments` is an adapter of the user's own, started as before. It has no identifier, so it can never be resolved as a package of Blossom, and its origin is never read from what it says.

### Measured

One Bun executable that runs a file of JavaScript per adapter, against `bun build --compile`, which makes one executable per adapter with Bun inside. Bun 1.4.5, Apple M3 Pro, macOS 26.3, the adapters of this repository; start is from launch until the answer to `initialize`, seven runs each with a temporary home and `PATH=/usr/bin:/bin`; memory is the resident size one second after.

| | One runtime and a file per adapter | One executable per adapter | Today: `bun run source/main.ts` |
|---|---|---|---|
| Size of one adapter | 17 to 40 KB | 89 MB | the source, and Bun installed by the user |
| Size of the six | 164 KB, plus the runtime once: 85 MB | 535 MB | |
| Download of an update from the catalog | the package, tens of KB | 89 MB | |
| Start, median | 20 to 36 ms | 24 to 31 ms, and about 950 ms the first time a new executable runs | 37 to 41 ms |
| Resident memory | 23 to 24.5 MiB | 22 to 23 MiB | 30 MiB |
| Architectures | the runtime's: arm64 here; Intel needs a second runtime | each executable's | the user's Bun |

Both run alike once started. The file per adapter is what keeps a package small enough to download from the catalog and to check by hash, and the executables would weigh more than six times the app.

## Consequences

- A user who installs Blossom runs the adapters it includes without Bun and without a clone; `bun run dev` and every configuration written before keep working as before, as adapters of origin own.
- The app grows by the runtime, about 85 MB on Apple silicon, and the packages, under 200 KB. A universal app needs the Intel runtime too, about 94 MB more, or one app per architecture.
- The runtime starts with `--no-env-file --config=/dev/null --no-install` and without `BUN_OPTIONS`, so a `.env` or a `bunfig.toml` in the folder of the configuration, the options of `BUN_OPTIONS` or a package Bun would fetch cannot add code to an adapter. The rest of the environment of Blossom still reaches the runtime, as it reaches every adapter.
- The runtime is signed with the app: ad hoc in a build of Xcode, and in a release with the Developer ID, the hardened runtime and the entitlements Bun's own signature has for its JIT, `apps/macos/signing/runtime.entitlements`; see [../roadmap/distribution.md](../roadmap/distribution.md#signing-with-a-developer-id-and-notarizing).
- Updating Bun is a change of `packageManager` and of the Bun of the machine that builds. The packages are built again with it, and their digests change.
- A package from the catalog that someone rewrites whole on the disk, manifest included, still runs: like the configuration file, the plugins and the sockets, the folder is the user's, and a process of the user can already change what Blossom runs. Changing one file without its manifest is caught, and that package is passed over. Because a package of the catalog with a higher version takes the place of the included one, the installer of the catalog keeps the digest of each package it installed from a signed index under `catalog.installed` of `state.json`, next to the configuration, and the core accepts a package of the catalog only with that digest; see [catalog.md](catalog.md).
- Rejected: one executable per adapter, for its size and its download.
- Rejected: asking the user to install Bun, and finding it in the `PATH`; [commands.md](commands.md) still does that for a command of the user's own.
- Rejected: another runtime such as Node or Deno: the adapters and their SDK are written for Bun.
- Rejected: an archive per package. The manifest pins each file by its hash, so the catalog serves the files as they are and nothing is unpacked.
