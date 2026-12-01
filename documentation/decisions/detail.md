# Detail shows what an adapter sends of a turn, within fixed limits

**Status:** accepted. Provisional, for the maintainer to confirm: see [Provisional decisions](../roadmap/README.md#provisional-decisions). It answers decisions 2, 3 and 4 of [../roadmap/detail.md](../roadmap/detail.md) with the option that changes least.

## Context

[../roadmap/detail.md](../roadmap/detail.md) specifies four messages for the detail panel and peek: the subagents a session runs, its context, the steps of its turn and what it printed. It left three questions open before the steps and the output could be built: whether what an agent says and prints may be shown on a screen someone else can see, which limits to use, and whether a step can fail.

## Decision

- **Shown without a preference.** The steps, the context and the output are shown in detail for every adapter that sends them. Detail opens only when the user asks for it, with a click or a key on a row of peek or from the command bar; it never opens by itself, and nothing of a turn reaches the ear, live, a toast or peek, apart from the number of subagents. What an adapter sends is its choice: no adapter of this repository sends the output of a real agent, see [hooks.md](hooks.md).
- **The limits of the specification.** 4 labels of context of 40 characters each, 50 steps of 240, and 12 lines of output of 240, with the line being written drawn after them. A text of output is cut to its last 64 KiB.
- **A step can fail.** `failed` is a status of a plan entry, next to the three of the Agent Client Protocol. An ACP agent never sends it and loses nothing.
- **The host cleans everything.** Every string but the output is cleaned as a line; the output loses the escapes of a terminal, its controls and the characters that hide or reorder text, keeps its indentation, and never wraps. The rules are in [../architecture/protocol.md](../architecture/protocol.md).
- **A carriage return at the end of a text is held by the session in the core**, not by the adapter host. The specification put it in the host, which would have had to know where a turn begins to forget it; the session already knows, because a new turn forgets the output it belongs to. It reads the same: the carriage return and a line feed at the start of the next text are one line feed, and anything else after it starts the line again. Before a text that was cut, the carriage return starts the line again, because what followed it was cut away.
- **The SDK cuts before it sends**, so an adapter does not pay for what the host drops: the lists to their limits, counting only entries with a character that is not white space, a string to four times its limit after its leading white space, and a text of output to just above 64 KiB, so the host still sees that it was cut. The host cuts again with its own rules; the SDK only keeps a huge string from crossing the pipe.

## Consequences

- Turning the steps and the output off for a screen someone else can see would be a preference in the core and a switch in the General pane; nothing else changes.
- A limit is a constant: `LONGEST_LABEL`, `KEPT_LABEL_COUNT` and `KEPT_ENTRY_COUNT` in `crates/infrastructure/src/adapter/translation.rs`, `LONGEST_LINE` in `line.rs` and `LONGEST_TEXT` in `terminal.rs`, `KEPT_LINE_COUNT` and `LONGEST_LINE` in `crates/domain/src/session/output.rs`, and the same numbers in `sdks/adapter/source/text/limits.ts`.
- Rejected: a preference that hides the steps and the output, off by default, which would hide the panel the design draws from every user who never finds it; a step that fails shown as completed, which tells the user something that is not true.
