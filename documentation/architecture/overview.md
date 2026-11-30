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
| domain | `crates/domain` | Agents, sessions, requests, priority. Depends on nothing. |
| application | `crates/application` | `NotchState`, the pure `reduce(state, event)`, the `Notch` use cases, and the ports. |
| infrastructure | `crates/infrastructure` | Implements the ports: adapter processes, Extism plugins, the configuration file. |
| protocol | `crates/protocol` | Wire contracts shared with adapters and plugins. Types only. |
| bridge | `crates/bridge` | UniFFI facade: start the core, subscribe to state, send an intent. |
| presentation | `apps/macos/sources/presentation` | SwiftUI views and the theme. |
| platform | `apps/macos/sources/platform` | AppKit: the non-activating panel and notch geometry. |

Business rules live in the Rust core. The Swift app renders what it receives and sends intents back. Windows and Linux will bring their own UI on top of the same core, so nothing in `crates/` depends on Apple frameworks.

## Data flow

1. The app starts the core with the path of the configuration file.
2. The core launches every adapter listed there and sends `initialize`.
3. Each adapter answers with its manifest and then reports sessions.
4. Infrastructure translates wire messages into application events.
5. The reducer produces the next `NotchState`; observers receive the `Ear` projected from it.
6. The bridge maps the `Ear` to FFI records; the Swift wrapper exposes them as an `AsyncStream`.
7. Views render the `Ear`. User intents travel back through `Core.send(intent:)`.

## Composition roots

- Rust: `crates/bridge/src/core.rs` picks the infrastructure implementations.
- Swift: `apps/macos/sources/application/composition.swift` wires core, model, views and window.

## Integrations

- **External adapters** are separate processes. See [protocol.md](protocol.md).
- **WASM plugins** run in an Extism sandbox without WASI or host functions. A plugin exports `describe`, which returns its manifest. Only this host interface exists so far. The plugin SDK cannot link a native test binary because the Extism imports exist only inside a WASM host, so its crate disables tests.

## Build pipeline

Turbo drives every workspace through a `package.json`.

- `@blossom/bridge#generate` builds the crate and writes the Swift bindings and C header.
- `@blossom/bridge#build` compiles the static library for arm64 and x86_64 and wraps it in `core.xcframework`.
- `@blossom/macos#generate` runs XcodeGen. The `.xcodeproj` is generated and ignored.
- `@blossom/macos#build` depends on both.

The Xcode build and tests are not cached by turbo: Xcode's own incremental build is faster than restoring derived data. Tests run through `xcrun xctest` as a child process so they inherit the caller's file permissions when the checkout sits in a protected folder such as `~/Documents`.

## Configuration

The core reads one JSON file. Its path is `~/Library/Application Support/Blossom/configuration.json`, or the value of `BLOSSOM_CONFIGURATION`. A missing file means no adapters.

```json
{
  "adapters": [{ "command": "bun", "arguments": ["run", "source/main.ts"] }]
}
```

Adapters start in the folder that contains the file, so commands may be relative to it.

An app launched from Finder does not inherit the shell `PATH`. Until the core resolves commands itself, a configuration meant for a Finder launch uses absolute paths, such as `/Users/you/.bun/bin/bun`. `bun run dev` starts the app from the terminal, so the mock configuration can say `bun`.
