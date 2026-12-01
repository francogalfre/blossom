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

### The same field for plugins

- Layers: protocol, plugin SDK, infrastructure.
- The plugin manifest gains the same optional `logo`, with the same validation.
- Done when: the plugin host returns the logo with the description, and [../architecture/plugins.md](../architecture/plugins.md) describes it. No interface work: plugins have no surface yet.

### The catalog

- Layers: the macOS app resources. The catalog is shapes only; it holds no colors and no rules.
- Add the logos in the two catalog tables of the specification, each as path data under its catalog name, taken from Simple Icons at the pinned version. Take Codex from OpenAI's official brand assets, as the specification says. Do not add any product from the "wanted" table.
- Add the trademark notice to the About pane's licenses and to the repository.
- Done when: every name in the specification resolves to a shape, an unknown name falls back to initials, and nothing that is not in the tables ships.

Built, and waiting for the owner: whether marks whose owners ask for permission may ship is a question in [README.md](README.md), and the pull request of the catalog is not merged until it is answered. The About pane is not done either. What was found and decided while building:

- **Amp is not in the catalog.** The entry `amp` of Simple Icons is the logo of AMP, the web framework, so it would have shown the wrong brand. It moved to the products without a source, and it is a question for the owner.
- **Codex is the logo of OpenAI.** The official logo kit holds OpenAI's Blossom logo and its wordmark, and no mark of Codex alone. Its path was scaled as a whole to fill the 24 box, which drops the margin the file leaves around the mark. No other shape was changed at all.
- **The catalog is one file**, `apps/macos/resources/logos/catalog.json`: a name and its path data per entry. All but Codex are copied character for character from the pinned package. A test holds the list of names, which mirrors the tables of the specification, and fails when the file has another set; it does not read the tables.
- **The notice** is [../trademarks.md](../trademarks.md), with the source and the license on record of every logo and what is known about the terms of their owners. The README of the repository links it. A shorter form ships in the app as `trademarks.txt`, with the full text of the one license that asks for it.
- **The About pane does not show it.** Its Licenses link opens the `LICENSE` file, and what that link should open is already a question for the owner. Until then no user sees the notice without opening the app bundle.
- An unknown name falls back to initials because no tile draws a logo from the catalog yet. The type that looks a name up, and a test that every entry is a shape the app can draw, come with it.

### The tile draws it

- Layers: presentation, theme.
- A tile with a logo draws the shape tinted with the agent's foreground color at 60% of the tile, and keeps its VoiceOver label. Without a logo it draws initials, as today.
- Done when: with the mock, the ear shows a catalog logo, a sent logo and initials side by side, at 20 points; a dark logo on a light tile stays visible on the notch; no literal value appears outside the theme.
