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

Done. What the specification left open and was decided while building, each of them the maintainer's to change:

- The Agent Client Protocol has no logo for an agent. Its second version has an `Icon` for resource links, a URI to an image, which [../decisions/logos.md](../decisions/logos.md) rules out, so the two forms above are Blossom's own.
- The check lives in the domain, next to the check of a color, and infrastructure applies it. Path data must follow the grammar of an SVG path, not only its alphabet.
- A sensible length is 8192 characters, a little under twice the longest shape of the catalog. No number may be above 1 000 000 in size, and the radius of an arc is zero or at least 0.000001. With the line the reader of the app draws where an arc cannot be computed, as for a span too small to measure, no value that is not finite reaches a shape.
- A catalog name is one lowercase word of letters and digits, 32 characters at most. A name of that form that the catalog does not have still reaches the app, which shows initials.
- A `logo` in a form the host does not know is dropped like an invalid one, so a later form does not cost an older Blossom the agent. A `logo` with both forms at once is dropped too: the task gives two forms, and the adapter SDK does not let both be written.
- The check does not look at where the shape is. Path data that draws outside the 24 by 24 box, or draws nothing, passes; what the tile does with it belongs to the task that draws it.
- The mock gives its first agent a logo of the catalog, `jenkins` since the catalog was settled, its second a mark of its own in dark on a light tile, and the others none, so `overflow.json` shows the three cases side by side.
- The Claude Code adapter names the `claude` logo. The catalog does not ship it, so its tile shows initials until it does.

### The same field for plugins

- Layers: protocol, plugin SDK, infrastructure.
- The plugin manifest gains the same optional `logo`, with the same validation.
- Done when: the plugin host returns the logo with the description, and [../architecture/plugins.md](../architecture/plugins.md) describes it. No interface work: plugins have no surface yet.

Done. The check and the translation are the ones of an agent, shared in infrastructure, and a logo the host cannot use is dropped while the plugin stays. Tests cover the description built from a manifest, and since the contract of phase 9 the sample plugin, which carries a logo, is loaded as a WASM module through Extism.

### The catalog

- Layers: the macOS app resources. The catalog is shapes only; it holds no colors and no rules.
- Add the logos in the two catalog tables of the specification, each as path data under its catalog name, taken from Simple Icons at the pinned version. Take Codex from OpenAI's official brand assets, as the specification says. Do not add any product from the "wanted" table.
- Add the trademark notice to the About pane's licenses and to the repository.
- Done when: every name in the specification resolves to a shape, an unknown name falls back to initials, and nothing that is not in the tables ships.

Built. Several decisions are provisional and are listed under "Provisional decisions" in [README.md](README.md#provisional-decisions) for the maintainer to confirm. What was found and decided while building:

- **Amp is not in the catalog.** The entry `amp` of Simple Icons is the logo of AMP, the web framework, so it would have shown the wrong brand. It moved to the products without a logo to ship.
- **Codex is the logo of OpenAI.** The official logo kit holds OpenAI's Blossom logo and its wordmark, and no mark of Codex alone. Its path was scaled as a whole to fill the 24 box, which drops the margin the file leaves around the mark. No other shape was changed at all.
- **The catalog is one file**, `apps/macos/resources/logos/catalog.json`: a name and its path data per entry. All but Codex are copied character for character from the pinned package. A test holds the list of names, which mirrors the tables of the specification, and fails when the file has another set; it does not read the tables.
- **The notice** is [../trademarks.md](../trademarks.md), with the source and the license on record of every logo and the terms of the trademark holders whose logos are held back. The README of the repository links it. A shorter form ships in the app as `trademarks.txt`, with the credit the license of one logo asks for.
- **Nine logos of the approved list are held back**: Claude, Gemini, GitHub Copilot, GitHub Actions, Bitbucket, Vercel, Cloudflare, Docker and Xcode. Their trademark holders ask for permission before their marks are used, and [../decisions/logos.md](../decisions/logos.md) keeps such a logo out. The specification keeps their rows in a table of their own, and [../trademarks.md](../trademarks.md) quotes the terms.
- **The About pane reaches the notice.** Its Licenses link opens [../licenses.md](../licenses.md), which names the license of Blossom, of its font and of its logos and links the notice.
- **A name is looked up when a tile is drawn.** `LogoCatalog` reads the file once at launch and the composition root hands it to the views. A name it does not have shows initials. A test reads every entry through it and holds each to a shape the app can draw inside its box.

### The tile draws it

- Layers: presentation, theme.
- A tile with a logo draws the shape tinted with the agent's foreground color at 60% of the tile, and keeps its VoiceOver label. Without a logo it draws initials, as today.
- Handed over by the first task: the shape is filled with the nonzero rule; whatever reads path data in the app reads everything the check of the core accepts; a shape that draws outside its box, or draws nothing, must not leave its tile or cover anything else; and [../troubleshooting.md](../troubleshooting.md) gains an entry for a tile that shows initials although its manifest has a logo.
- Done when: with the mock, the ear shows a catalog logo, a sent logo and initials side by side, at 20 points; a dark logo on a light tile stays visible on the notch; no literal value appears outside the theme.

Done. With the mock and five agents the ear shows a logo from the catalog, a logo the adapter sends and initials side by side. What was decided while building; the provisional ones are also listed under "Provisional decisions" in [README.md](README.md#provisional-decisions):

- **The app reads path data into a shape.** There is no system call for it, so `Presentation` has a small reader for the grammar the core checks. The core stays the one that decides what a logo is. One file of path data, `crates/domain/src/logo/accepted.txt`, is read by the tests of both: the core must accept every line and the app must read every line.
- **Nonzero fill**, the default of SVG, so a hole stays a hole.
- **A shape outside its box is cut at the edge of the box**, 60% of the tile. The color of the tile always shows around the mark and nothing an adapter sends can cover its neighbours.
- **A shape that fills nothing leaves its tile without a mark.** Path data drawn to be stroked is the usual cause. The app does not judge what an adapter sends.
- **In a stack the mark is centered in the whole tile**, like initials, and the tile above covers its trailing edge.
- **The check of the core gained a floor for radii.** The radius of an arc is zero or at least 0.000001: a smaller one made the reader produce coordinates that were not numbers or were absurdly large. The reader also draws a line where an arc cannot be computed.

## Manual checks

Each of these needs clicking, typing or changing a setting of the system.

1. **The Licenses link.** Open the settings with `⌘,`, go to About and click Licenses. The browser opens `documentation/licenses.md` of the repository.
2. **VoiceOver.** With VoiceOver on, move to the ear, which is one element. It reads the name of the agent whose tile has a logo, as it does for a tile with initials.
3. **macOS 14 and 15.** Run the mock with `overflow.json` on each. The ear shows the first tile with a logo of the catalog, the second with the mark its adapter sends and the third with initials.
4. **The logos held back.** Read the table of logos held back in [../design/logos.md](../design/logos.md) and the terms quoted in [../trademarks.md](../trademarks.md), and settle each: ask its trademark holder, ship it as Codex ships, or leave it out.

