# Phase 2: requests

## Goal

The user answers a permission request in Blossom, and the agent continues.

## Scope

The round trip for permission requests: adapter to core to app and back. The core half is fully specified: its answer path is done and the cancelled outcome can start now. The interface half needs the owner's design of the request panel.

## Out of scope

Question requests, which have no protocol message yet. Remembering answers. Any panel form other than request.

## Tasks

### Answer path in the core

Done. Before it, the host recorded a permission request and never answered, and the adapter waited forever.

- Layers: domain, application, infrastructure, bridge, macOS app, mock.
- The domain request keeps the options the agent offered. The application gains an intent that resolves a request with one option, and the reducer removes the request. The adapter host port gains a way to answer; the infrastructure host remembers which connection and which JSON-RPC identifier each request came from, and writes the response defined in `crates/protocol`.
- The bridge exposes pending requests and the new intent. The SDK already resolves the promise when a response arrives.
- Done when: a reducer test covers resolving a request; with the mock, sending the intent makes the mock receive the outcome and continue its script; the badge leaves amber once nothing is pending; [../architecture/protocol.md](../architecture/protocol.md) no longer says the host does not answer.

### Cancelled outcome

- Layers: application, infrastructure.
- When a session is dismissed or its adapter goes away while a request is pending, the host answers `cancelled`, as ACP defines it.
- Done when: a reducer test covers it and no request stays pending for a session that no longer exists.

### Request panel

Blocked: needs the design of the panel and its keys. See the open questions in [README.md](README.md).

- Layers: presentation, platform, theme.
- Whatever the design, the focus rule holds: the panel may open by itself, it never takes keyboard focus by itself, and single-letter shortcuts work only after an explicit interaction.
