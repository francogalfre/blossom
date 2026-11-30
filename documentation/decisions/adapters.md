# Agents connect through external adapters

**Status:** accepted

## Context

Blossom must work with any agent, including ones that do not exist yet or are private. Linking vendor code into the app would tie releases to vendors and exclude everyone else.

## Decision

An adapter is a separate process that Blossom launches. Both sides speak versioned JSON-RPC 2.0 over stdio, one message per line. Method names, shapes and conventions follow the Agent Client Protocol where both overlap: `initialize`, `session/update`, `session/request_permission`, `camelCase` keys, `snake_case` discriminator values, an integer protocol version.

Where Blossom needs something ACP lacks, it adds a method under the same conventions. `session/started` is the first: in ACP the client creates sessions, while Blossom observes sessions that agents start on their own.

## Consequences

- An adapter can be written in any language. The JSON Schema is exported for that.
- An adapter that crashes cannot take the app down.
- The host skips messages it does not know, so adapters built for a later revision keep working.
- Check the current ACP specification before naming a new method.
- Rejected: in-process agent integrations, and a protocol invented from scratch.
