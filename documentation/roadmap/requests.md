# Phase 2: requests

## Goal

The user answers a permission request in Blossom, and the agent continues.

## Scope

The round trip for permission requests: adapter to core to app and back. Both halves are done: the answer path and the cancelled outcome in the core, and the request panel in the app.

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

Done. Before it, the app rendered only the ear and sent no intent, so nothing in Blossom could answer a request.

- Layers: presentation, platform, theme, macOS app, mock.
- Whatever the design, the focus rule holds: the panel may open by itself, it never takes keyboard focus by itself, and single-letter shortcuts work only after an explicit interaction.
- The panel grows from the notch as [../design/panels.md](../design/panels.md) draws it and behaves as [../product/notch.md](../product/notch.md) says under Requests. Every value is a theme token, and the three state colors take the values of the design.
- How the focus rule is kept, and what was rejected, is in [../decisions/keys.md](../decisions/keys.md).
- For now the presentation model holds whether the panel is open or was put off, and which pending request is shown. That is a stopgap, not a rule: the owner named only Swift layers for this task, [modes.md](modes.md) puts the mode of the notch in the core, and [../decisions/state.md](../decisions/state.md) rejects view models that own state. It moves with phase 6, not earlier, as [modes.md](modes.md) says.
- The window is a fixed canvas. Presentation reports the frame of the visible shape, and the platform layer watches the pointer inside it and takes the mouse only there.
- From three agents on, the mock raises a second request while the first is pending, with all four kinds of option under the labels of the design.
- How it was verified, with the mock: the panel opens at the request and a key posted to the app answers nothing; after the pointer enters, each key answers with its option and the mock continues its script; later closes the panel and the ear opens it again; when the pointer leaves, the keyboard is back with the window that had it.
- Adjusted after the owner reviewed it: a hover arms the keys only after a dwell, answers pause when the shown request changes, more than three options, or three that do not fit, take two rows, and a request that arrives after later is the one shown. The rules of the first two are in `PointerEngagement` and the last two in presentation, each with unit tests; the two rows were also checked on captures of the window. Nothing was checked with the pointer or the keyboard.
