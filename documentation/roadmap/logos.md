# Phase 12: logos

## Goal

Agents, and later pipelines and plugins, show their own logo in their tile.

## Scope

The manifest field, the catalog Blossom ships, and drawing the logo in the tile. The specification is [../design/logos.md](../design/logos.md): where a logo appears, what a logo is, where it comes from, and the catalog.

This phase does not depend on any other. It touches the same files as phase 2 in the protocol and the bridge, so start it after phase 2 merges.

## Out of scope

Surfaces for pipelines and plugins, which are not specified. Logos in color. Remembering logos between launches. Any product listed under "Wanted, without a source".

## Tasks

### A logo in the manifest

Today an agent announces a name and two colors.

- Layers: protocol, domain, application, infrastructure, bridge, adapter SDK, mock.
- The agent manifest gains an optional `logo` with two forms: `{ "catalog": "<name>" }` for a logo Blossom ships, or `{ "path": "<path data>" }` for one the adapter sends. Check the current Agent Client Protocol first and reuse its shape if it has one.
- Infrastructure rejects path data that is not path data: it accepts only the commands and numbers of an SVG path, and a sensible length. A manifest with an invalid logo keeps the agent and drops the logo.
- The domain identity carries the logo. The bridge exposes it on the tile record.
- The mock announces one agent with a catalog logo, one with its own path and one with none.
- Done when: the three cases reach Swift as a catalog name, a path and nothing; a reducer or translation test covers an invalid logo; [../architecture/protocol.md](../architecture/protocol.md) describes the field.

Done. What the specification left open and was decided while building, each of them the owner's to change:

- The Agent Client Protocol has no logo for an agent. Its second version has an `Icon` for resource links, a URI to an image, which [../decisions/logos.md](../decisions/logos.md) rules out, so the two forms above are Blossom's own.
- The check lives in the domain, next to the check of a color, and infrastructure applies it. Path data must follow the grammar of an SVG path, not only its alphabet.
- A sensible length is 8192 characters, a little under twice the longest shape of the catalog. No number may be above 1 000 000 in size, and the radius of an arc is zero or at least 0.000001. With the line the reader of the app draws where an arc cannot be computed, as for a span too small to measure, no value that is not finite reaches a shape.
- A catalog name is one lowercase word of letters and digits, 32 characters at most. A name of that form that the catalog does not have still reaches the app, which shows initials.
- A `logo` in a form the host does not know is dropped like an invalid one, so a later form does not cost an older Blossom the agent. A `logo` with both forms at once is dropped too: the task gives two forms, and the adapter SDK does not let both be written.
- The check does not look at where the shape is. Path data that draws outside the 24 by 24 box, or draws nothing, passes; what the tile does with it belongs to the task that draws it.
- The mock gives its first agent the `claude` logo of the catalog, its second a mark of its own in dark on a light tile, and the others none, so `overflow.json` shows the three cases side by side.
- The Claude Code adapter names the `claude` logo.

### The same field for plugins

- Layers: protocol, plugin SDK, infrastructure.
- The plugin manifest gains the same optional `logo`, with the same validation.
- Done when: the plugin host returns the logo with the description, and [../architecture/plugins.md](../architecture/plugins.md) describes it. No interface work: plugins have no surface yet.

Done. The check and the translation are the ones of an agent, shared in infrastructure, and a logo the host cannot use is dropped while the plugin stays. Tests cover the description built from a manifest; no test loads a WASM module, as before, so the path through Extism is read and not run.

### The catalog

- Layers: the macOS app resources. The catalog is shapes only; it holds no colors and no rules.
- Add the logos in the two catalog tables of the specification, each as path data under its catalog name, taken from Simple Icons at the pinned version. Take Codex from OpenAI's official brand assets, as the specification says. Do not add any product from the "wanted" table.
- Add the trademark notice to the About pane's licenses and to the repository.
- Done when: every name in the specification resolves to a shape, an unknown name falls back to initials, and nothing that is not in the tables ships.

### The tile draws it

- Layers: presentation, theme.
- A tile with a logo draws the shape tinted with the agent's foreground color at 60% of the tile, and keeps its VoiceOver label. Without a logo it draws initials, as today.
- Handed over by the first task: the shape is filled with the nonzero rule; whatever reads path data in the app reads everything the check of the core accepts; a shape that draws outside its box, or draws nothing, must not leave its tile or cover anything else; and [../troubleshooting.md](../troubleshooting.md) gains an entry for a tile that shows initials although its manifest has a logo.
- Done when: with the mock, the ear shows a catalog logo, a sent logo and initials side by side, at 20 points; a dark logo on a light tile stays visible on the notch; no literal value appears outside the theme.

Done for a logo the adapter sends. A name from the catalog keeps showing initials until the catalog is merged, with the type that looks a name up and the mock showing all three cases. What was decided while building; the ones taken while the owner was away are also listed in [README.md](README.md):

- **The app reads path data into a shape.** There is no system call for it, so `Presentation` has a small reader for the grammar the core checks. The core stays the one that decides what a logo is. One file of path data, `crates/domain/src/logo/accepted.txt`, is read by the tests of both: the core must accept every line and the app must read every line.
- **Nonzero fill**, the default of SVG, so a hole stays a hole.
- **A shape outside its box is cut at the edge of the box**, 60% of the tile. The color of the tile always shows around the mark and nothing an adapter sends can cover its neighbours.
- **A shape that fills nothing leaves its tile without a mark.** Path data drawn to be stroked is the usual cause. The app does not judge what an adapter sends.
- **In a stack the mark is centered in the whole tile**, like initials, and the tile above covers its trailing edge.
- **The check of the core gained a floor for radii.** The radius of an arc is zero or at least 0.000001: a smaller one made the reader produce coordinates that were not numbers or were absurdly large. The reader also draws a line where an arc cannot be computed.
