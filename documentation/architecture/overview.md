# Architecture

## Layers

```
presentation ─┐
              ├─▶ application ─▶ domain
infrastructure┘
```

Dependencies point inward only. Each layer is its own Rust crate or Swift target, so an import in the wrong direction does not compile.

| Layer | Where | Role |
|---|---|---|
| domain | `crates/domain` | Agents, sessions, requests, priority. Pure types and rules. Depends on nothing. |
| application | `crates/application` | The notch state, the reducer, the use cases and the ports. |
| infrastructure | `crates/infrastructure` | Implements the ports: adapter processes, Extism plugins, the configuration file. |
| protocol | `crates/protocol` | Wire contracts shared with adapters and plugins. Types only, no behavior. |
| bridge | `crates/bridge` | UniFFI facade: start the core, subscribe to state, send an intent. |
| presentation | `apps/macos/sources/presentation` | SwiftUI views and the theme. Renders, never decides. |
| platform | `apps/macos/sources/platform` | AppKit and system APIs. Knows nothing about agents. |
| application (Swift) | `apps/macos/sources/application` | Entry point and composition root of the app. |

Business rules live in the Rust core. The Swift app renders what it receives and sends intents back. Windows and Linux will bring their own interface on top of the same core, so nothing in `crates/` depends on Apple frameworks.

A rule of thumb for any new line of code: if another platform would need the same rule, it belongs in the core.

## The core

### State and reducer

`NotchState` in `crates/application` is the single source of truth. It changes in exactly one place: `reduce(state, event) -> state`, a pure function with no I/O and no clock. Everything that can happen is an `Event`. A user `Intent` enters the reducer wrapped in an event, so there is one path for every change.

### Projections

Views do not receive the whole state. The application projects it into a shape made for rendering. `Ear` is the projection for idle mode: which tiles to show, how many agents did not fit, and the highest priority. The rule "three tiles, then `+N`" lives there, not in Swift. `PendingRequest` is the projection of a permission request that waits for an answer: the agent that asked, what it wants to do and the options it offered.

### The running notch

`Notch` owns the state behind a lock. `Notch::start` loads the configuration and launches every adapter; each adapter pushes events into the notch from its own thread. `subscribe` registers an observer, which is called with the current state at once and after every change. Observers run while the state is locked, which keeps notifications in order; an observer must not call back into the notch.

`send` passes an intent through the reducer. When the reducer resolved a request, the notch tells the adapter host to answer it. It decides that while the state is locked and calls the host after releasing the lock, so nothing is written to an adapter while the state is held.

### Ports

The application declares what it needs as traits in `crates/application/src/ports`: an adapter host, a plugin host and a configuration store. Infrastructure implements them. The application never names an implementation.

### Concurrency

The core has no async runtime. The adapter host uses one operating system thread per adapter to read its output. Add a runtime only when blocking threads stop being enough, and record that decision.

## The bridge

`crates/bridge` exposes one object, `Core`, with three operations: start, subscribe and send. It owns the Rust composition root and defines its own FFI records; application and domain types never cross the boundary directly. Mapping from application types to FFI records happens in the bridge. An observer receives a `Snapshot`: the projections of one state, the ear and the pending requests, delivered together.

`bun run generate` produces the Swift bindings from this crate. See [pipeline.md](pipeline.md).

## The macOS app

Four targets, declared in `apps/macos/project.yml`:

| Target | Sources | May import |
|---|---|---|
| `Bridge` | `sources/bridge` and the generated bindings | the core xcframework |
| `Presentation` | `sources/presentation` | `Bridge` |
| `Platform` | `sources/platform` | system frameworks only |
| `Blossom` | `sources/application`, `resources` | all of the above |

- `Bridge` adds what the generated bindings lack. Today that is an `AsyncStream` of snapshots over the callback interface.
- `Presentation` holds an observable model, the views of each notch mode, reusable components and the theme.
- `Platform` holds the non-activating panel and the measurement of the notch.
- `Blossom` creates the core, the model, the views and the window, and connects them. Nothing else does.

## Data flow

1. The app starts the core with the path of the configuration file.
2. The core launches every adapter listed there and sends `initialize`.
3. Each adapter answers with its manifest and then reports sessions.
4. Infrastructure translates wire messages into application events.
5. The reducer produces the next state; observers are called with it.
6. The bridge projects the state into a snapshot of FFI records; the Swift wrapper exposes the snapshots as an `AsyncStream`.
7. The composition root assigns the ear of each snapshot to the model, and the views render it.
8. User intents travel back through `Core.send(intent:)` into the reducer. An intent that resolves a request also makes the adapter host write the answer to the adapter that asked.

## Composition roots

- Rust: `crates/bridge/src/core.rs` picks the infrastructure implementations.
- Swift: `apps/macos/sources/application/composition.swift` wires core, model, views and window.

## Integrations

- **External adapters** are separate processes. See [protocol.md](protocol.md).
- **WASM plugins** run in process, in a sandbox. See [plugins.md](plugins.md).

## Configuration

The core reads one JSON file. Its path is `~/Library/Application Support/Blossom/configuration.json`, or the value of `BLOSSOM_CONFIGURATION`. A missing file means no adapters.

```json
{
  "adapters": [{ "command": "bun", "arguments": ["run", "source/main.ts"] }]
}
```

Adapters start in the folder that contains the file, so commands may be relative to it.

An app launched from Finder does not inherit the shell `PATH`. Until the core resolves commands itself, a configuration meant for a Finder launch uses absolute paths, such as `/Users/you/.bun/bin/bun`. `bun run dev` starts the app from the terminal, so the mock configuration can say `bun`.

## Recipes

How the common changes cross the layers. Each one is a single change set, documentation included.

### A new message in the adapter protocol

1. Add the type to `crates/protocol` and to the union of messages it belongs to.
2. Translate it into an event in the adapter host of `crates/infrastructure`.
3. Mirror the type in `sdks/adapter/source/protocol` and expose a method on the host interface.
4. Make the mock adapter send it.
5. Describe it in [protocol.md](protocol.md). A breaking change bumps the protocol version.

### A new thing the notch can know or do

1. Add the entity or value object to `crates/domain` if the concept is new.
2. Add the event, or the intent, to `crates/application` and handle it in the reducer. Add a reducer test.
3. Extend the projection that the views need.
4. Add the field to the FFI records in `crates/bridge` and map it.
5. Run `bun run generate`, then render it in `presentation`.

### A new visual value

Add the token to the matching file in `apps/macos/sources/presentation/theme/`, then use it from the view. Never the other way around.

### A new capability from the outside world

Declare a port in `crates/application/src/ports`, implement it in `crates/infrastructure`, and choose the implementation in the Rust composition root.
