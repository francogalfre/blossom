# Blossom

A control center for AI coding agents that lives in the MacBook notch. Open source, MIT.

Blossom shows which agents are running, tells you when one needs you, and stays out of the way the rest of the time. It works with any agent: an external adapter is a small process that speaks JSON-RPC over stdio, in any language.

This repository is at the scaffolding stage. What exists is a walking skeleton: a mock adapter reports two agents, or the Claude Code adapter its real sessions and permission requests, the Rust core reduces that into state, and the macOS app draws their tiles next to the notch.

## Requirements

- macOS 14 or later, Xcode 16 or later
- [Bun](https://bun.sh), [rustup](https://rustup.rs) and [Homebrew](https://brew.sh)

## Getting started

```sh
bun install
bun run bootstrap
bun run dev
```

`bootstrap` installs the pinned Rust toolchain, xcodegen, periphery, cargo-machete and the git hooks. `dev` builds everything and runs the app with the mock adapter.

## Commands

| Command | What it does |
|---|---|
| `bun run generate` | UniFFI bindings, protocol JSON Schema, Xcode project |
| `bun run build` | Builds every workspace |
| `bun run lint` | Linters, unused-code checks and the naming check |
| `bun run format` | Formats Rust, TypeScript and Swift |
| `bun run test` | Rust, Swift and adapter tests |

## Layout

| Path | What lives there |
|---|---|
| `apps/macos` | SwiftUI and AppKit app |
| `crates/domain` | Entities and value objects |
| `crates/application` | State, reducer, use cases and ports |
| `crates/infrastructure` | Adapter host, plugin host, configuration storage |
| `crates/protocol` | JSON-RPC message types and JSON Schema |
| `crates/bridge` | UniFFI facade and xcframework build |
| `sdks/adapter` | TypeScript SDK to write adapters |
| `sdks/plugin` | Rust SDK to write WASM plugins |
| `adapters/mock` | Adapter that fakes two agents |
| `adapters/claude` | Adapter for Claude Code |
| `plugins/tally` | Sample plugin: a count |

## Documentation

Everything is in [documentation/](documentation/README.md): vision, architecture, decisions, roadmap and how to contribute.

## Trademarks

Blossom ships the logos of other products to identify their sessions. Each one is a trademark of its owner and implies no endorsement. The notice and the source of every logo are in [documentation/trademarks.md](documentation/trademarks.md).
