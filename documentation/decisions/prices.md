# The usage plugins estimate a cost from a list of prices they carry

**Status:** accepted, provisional

## Context

`plugins/usage` counts the tokens Claude Code used, and `plugins/rollouts` those Codex used. A number of tokens says little until it is a price: the user wants to know what a day of work would cost at the prices the provider publishes. A plugin that asks the network for the prices would ask for a host only to read a page that changes a few times a year, and would send its requests while it reads the user's logs, which [permissions.md](permissions.md) and the guide ask a plugin to avoid. The maintainer decided that the cost lives inside the plugin of each tool, with the date of its prices shown in the panel. This choice is provisional, for the maintainer to confirm, and listed in [Provisional decisions](../roadmap/README.md#provisional-decisions).

## Decision

- **Each plugin carries the list of its provider**, in its own code: Anthropic in `plugins/usage/src/prices.rs`, OpenAI in `plugins/rollouts/src/prices.rs`. A list has its provider, the date its prices were read, `updated`, and one entry per model: input, output, cache read, the short and the long cache write, and, for a model whose price changes with the length of the prompt, the prices above that length. Prices are kept in millionths of a dollar for each million tokens, so no figure is rounded.
- **Only the official page of each provider.** Every figure was read from the page of the provider, and nothing from a list kept by another project or by a third party:

  | Provider | Page | Read |
  |---|---|---|
  | Anthropic | [platform.claude.com/docs/en/about-claude/pricing](https://platform.claude.com/docs/en/about-claude/pricing), Model pricing and Long context pricing; the identifier of each model from [the models overview](https://platform.claude.com/docs/en/about-claude/models/overview), the overview of each model under `platform.claude.com/docs/en/models/` and [model deprecations](https://platform.claude.com/docs/en/about-claude/model-deprecations) | 2 December 2026, 02:41 UTC |
  | OpenAI | [developers.openai.com/api/docs/pricing](https://developers.openai.com/api/docs/pricing), the Standard tables and the grouped table of specialized models | 2 December 2026, 02:41 UTC |

  A model the page does not price, or whose identifier the provider's own pages do not give, has no entry: Claude 3 and older, `gpt-5-codex`, `gpt-5.1-codex`, `gpt-5.1-codex-max` and `gpt-5.2-codex` among them. Of the models for Codex, the page prices only `gpt-5.3-codex`.
- **A model is named exactly.** The name in the log is put in lowercase and anything before its last `/` is dropped; it then matches an entry only when it is the same, or the same followed by a dated snapshot, `-20250929` or `-2025-08-07`. A longer name of a family, such as `gpt-5-codex` against `gpt-5`, or `claude-opus-4-1-20250805` against `claude-opus-4`, has no price rather than the price of another model.
- **What has no price says so.** The tokens of a model without an entry, of a cache read or a cache write the page does not price, and of a prompt above a length the page does not price are counted and left out of the cost, and the cost then reads `≥ $1.23`, or "No price" when nothing of it was priced. A cache write whose duration the log does not say is priced at the short write and also makes the cost `≥`. So does a total read in part. The saving of the cache, cache reads priced at the input less their own price, reads `≥` whenever the cost does.
- **What it does not price.** Batch, fast or priority modes, regional or US-only processing and any discount of a plan or a contract: the logs do not say which applied, and the estimate is the standard price of the first-party API. The README of each plugin says so: the panel shows an estimate at list prices, not a bill, and a subscription is not charged by the token.
- **How the list is updated, and by whom.** By a pull request that changes the prices file of a plugin, with the date in `updated`, this table, the table of the README of the plugin, and its tests. Whoever opens it reads the official page again, never another list; the maintainer reviews it and publishes the plugin, which, as [catalog.md](catalog.md) says, takes a new version, since a published version never changes its bytes. Nothing updates the list by itself, and nothing is read from the network.

## Consequences

- The cost is right as of `updated`, and can be wrong by the next change of a price until a new version of the plugin is published; the date in the panel is what tells the user how old it is.
- A new model shows its tokens with "No price" until the list names it, which is truer than borrowing the price of the nearest name.
- Two plugins carry two lists, each of the provider of its tool, and share the code that prices, in `sdks/ledger`.
- Rejected: reading the prices from a page or an API at run time, which asks for a host and sends requests while the plugin reads the logs; a list shared by both plugins, which would grant one provider's plugin the prices of the other for nothing; matching the longest name of a family, which prices an unknown model as an older one; copying a list from another project.
