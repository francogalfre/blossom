# Phase 2: requests

## Goal

The user answers a permission request in Blossom, and the agent continues.

## Scope

The round trip for permission requests: adapter to core to app and back. The core half is done: the answer path and the cancelled outcome. The interface half needs the owner's design of the request panel.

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

Done. Before it, a request that stopped being pending without the user resolving it was dropped silently, and the adapter waited forever.

- Layers: application, infrastructure, macOS app.
- When a session is dismissed or its adapter goes away while a request is pending, the host answers `cancelled`, as ACP defines it.
- The adapter host port answers with an outcome, the selected option or cancelled. A pure function next to the reducer derives one outcome for every request that stops being pending, whatever the event, so a request whose session is dismissed and a request for a session the host does not know are both answered `cancelled`.
- For an adapter that is gone nothing can be written, so the host only drops its pending requests: the infrastructure host raises an event that withdraws each one, and the reducer removes it. The sessions of that adapter stay; that is a known gap in [README.md](README.md).
- The app ignores `SIGPIPE`, so a write to an adapter that just exited fails instead of terminating Blossom.
- Done when: a reducer test covers it and no request stays pending for a session that no longer exists.

### Request panel

Blocked: needs the design of the panel and its keys. See the open questions in [README.md](README.md).

- Layers: presentation, platform, theme.
- Whatever the design, the focus rule holds: the panel may open by itself, it never takes keyboard focus by itself, and single-letter shortcuts work only after an explicit interaction.
