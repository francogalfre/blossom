# The number of subagents shows only while its session works

**Status:** accepted. Provisional, for the maintainer to confirm: see [Provisional decisions](../roadmap/README.md#provisional-decisions). It answers decision 6 of [../roadmap/detail.md](../roadmap/detail.md).

## Context

A session says how many subagents it runs with `subagents_update`. The design draws the number as a neutral chip on the row of peek, with no condition. A session is working while its subagents run, so a row that is done, failed or needs you and still shows a number says something the status contradicts, or an adapter forgot to send zero.

## Decision

The chip shows on a row of peek only while its session works and has no pending request, and only above zero. The core keeps the number whatever the status, and the row shows it again when the session works again. It is shown nowhere else: not in detail, not in live, not in the ear.

## Consequences

- An adapter that never sends zero leaves no stale chip on a finished row.
- A session that waits for the user while a subagent still runs in the background shows no chip. Showing it there is a change of the projection, `SessionRow::project` in `crates/application/src/mode/peek/row.rs`, and nothing else.
- Rejected: the chip in every status, as the design draws it.
