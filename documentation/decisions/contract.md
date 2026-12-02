# The plugin contract is four exports and four blocks

**Status:** accepted

## Context

[contributions.md](contributions.md) says what a plugin may contribute: an indicator, commands and a panel, described with the parts Blossom already has. It does not say how a plugin describes them, which parts those are, or how the contract changes later. Each choice below is the most conservative option. They are provisional, for the maintainer to confirm, and listed in [Provisional decisions](../roadmap/README.md#provisional-decisions).

## Decision

A plugin exports up to four functions with fixed names, `describe`, `indicator`, `command` and `panel`, and each one takes and returns JSON. The manifest that `describe` returns says which of the other three the host may call. The shapes are types in `crates/protocol/src/plugin`, with a JSON Schema generated from them like the one of the adapter protocol.

- **One version, in the manifest.** `contractVersion` is one integer that changes only on a breaking change. A plugin that speaks another version is not loaded and is told why. An addition does not change it: the host ignores a key it does not know. A host function an older host does not link is not such an addition, since a plugin that needs it cannot run there: version 2 adds those of [alerts.md](alerts.md), and a host of version 2 also loads version 1. The version a plugin says is the version of the host it needs.
- **The manifest declares, the host asks.** An export the manifest does not declare is never called, and the contract gives a plugin no way to call the host. The version is read first and alone, so a manifest of a later shape is still told which version it speaks.
- **The host names the plugin.** The manifest carries a display name and no identifier. Who a plugin is, for its settings and its permissions, is the name of its file, which the user or the host gives it and the plugin cannot claim.
- **A contribution is declared with `true`.** If a contribution ever takes options they arrive as keys next to it, because a host of version 1 reads a boolean there.
- **A command identifier is a short lowercase word.** Letters, digits, dots, underscores and hyphens, 64 at most. Loosening that later is an addition; tightening it would not be.
- **A panel is a header and blocks.** The header is a title and one secondary line. The blocks are rows, chips, a code block and buttons, and nothing else. A block of another kind makes the answer unreadable, so a plugin written for a later Blossom fails whole and never draws half a panel.
- **A button runs a command of its own plugin.** It carries the identifier of that command and nothing else: no link and no input.
- **No state and no color.** An indicator is a label and a value on a neutral chip, and the chips of a panel are neutral. State color stays with sessions.
- **Plain text within limits.** Every text is one line without control characters, characters that reorder a line, or characters that are drawn as nothing; a code block is the only text that may be long or hold line feeds. A manifest that breaks a limit is refused, not cut to fit.
- **The sample is a count.** `plugins/tally` keeps a number the user changes with two commands. The usage indicator the specification proposed needs the files of the user's agents, which a sample must not read.

## Consequences

- An author writes four functions, or implements one trait of the SDK, and never learns how Blossom draws.
- A new kind of block or a new export is an addition; removing one, or changing what a field means, is a new version. A plugin that uses a block its host does not have yet has no panel on that host, and finds out when the panel is asked for, not when it loads.
- A plugin cannot mark something as urgent. If indicators ever carry state, it is a new field and a new decision.
- A plugin cannot link to a web page from its panel. Opening the browser would be something a plugin does to the machine, which is a permission, not a block. Replaced by [blocks.md](blocks.md): a link opens only a page of a host the plugin was granted, and only when the user picks it.
- Text that is too long or not plain costs the plugin its manifest, or later its answer. The author sees the reason; the user sees a plugin that did not load.
- Rejected: exports named by the manifest, which adds a level of indirection that nothing needs.
- Rejected: one `call` export with a discriminator, which wraps every question and every answer in a second envelope.
- Rejected: an object in place of `true` for each contribution, ready for options that do not exist.
- Rejected: an identifier in the manifest, which a second plugin could copy to take the settings of the first.
- Rejected: reading unknown blocks as empty, which would draw a panel its author never saw.
- Rejected: cutting long text to fit, which shows the user something the plugin did not say.
