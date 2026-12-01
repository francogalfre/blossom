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

Done, except for the About pane. What was found and decided while building:

- **Amp is not in the catalog.** The entry `amp` of Simple Icons is the logo of AMP, the web framework, so it would have shown the wrong brand. It moved to the products without a source, and it is a question for the owner.
- **Codex is the logo of OpenAI.** The official logo kit holds the Blossom and the wordmark, and no mark of Codex alone. Its path was scaled as a whole to fill the 24 box, which is the only change any shape went through.
- **The catalog is one file**, `apps/macos/resources/logos/catalog.json`: a name and its path data per entry, copied character for character from the pinned package. A test fails when the names differ from the tables of the specification.
- **The notice** is [../trademarks.md](../trademarks.md), with the source and the license on record of every logo, linked from the README of the repository, and it ships in the app as `trademarks.txt`.
- **The About pane does not show it.** Its Licenses link opens the `LICENSE` file, and what that link should open is already a question for the owner. The notice is ready for whatever page answers it.
- An unknown name falls back to initials because no tile draws a logo yet; the next task keeps that true when it does.

### The tile draws it

- Layers: presentation, theme.
- A tile with a logo draws the shape tinted with the agent's foreground color at 60% of the tile, and keeps its VoiceOver label. Without a logo it draws initials, as today.
- Done when: with the mock, the ear shows a catalog logo, a sent logo and initials side by side, at 20 points; a dark logo on a light tile stays visible on the notch; no literal value appears outside the theme.
