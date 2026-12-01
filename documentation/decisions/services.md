# A service is announced in the list of agents

**Status:** accepted. Provisional, for the maintainer to confirm: see [Provisional decisions](../roadmap/README.md#provisional-decisions).

## Context

The adapter of a CI/CD service has to announce that service the way an adapter announces an agent, so that the service gets a tile. The manifest could keep its one list, `agents`, and hold services in it, or gain a second list, `services`, with the same fields.

## Decision

One list. A service is announced in `agents`, with an `agentId`, a display name, its colors and a logo, and its runs are sessions of it. In the core a service is an `AgentIdentity`. A session is a run because it carries stages, not because of who announced it.

## Consequences

- Nothing in the core treats a service differently from an agent: the tile, the stack, the limit of three, the priority, the badge, the toast and the request are the same, as [pipelines.md](pipelines.md) asks. What differs, the stages, belongs to the session. A second list would add a second namespace of identifiers and a second form of `session/started` for no behavior.
- The wire calls a service an agent. [../architecture/protocol.md](../architecture/protocol.md) says so where it describes the manifest.
- It can be undone without breaking adapters: a `services` list can be added later, within the same protocol version, and `agents` keeps working for the adapters that used it. The other way round, dropping a second list once adapters use it, would break them.
- Rejected: a second list, `services`, with `serviceId` in `session/started`; and a `kind` on each entry of `agents`, which nothing would read.
