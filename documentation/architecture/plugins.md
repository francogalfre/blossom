# Plugins

A plugin is a WASM module that runs inside Blossom. Plugins are meant for small additions: an indicator, a command, a panel. Anything that drives an agent is an adapter, not a plugin; see [protocol.md](protocol.md).

Only the host interface exists. No plugin is loaded by the running app yet.

## What exists

| Piece | Where | State |
|---|---|---|
| Port | `PluginHost` in `crates/application/src/ports` | declared |
| Host | `ExtismPluginHost` in `crates/infrastructure/src/plugin` | loads a module and reads its manifest |
| Contract | `PluginManifest` in `crates/protocol` | display name only |
| SDK | `sdks/plugin` | re-exports the contract and the Extism entry points |

The host is not wired into the composition root. Nothing calls it.

## Contract

A plugin is a `cdylib` built for `wasm32-unknown-unknown`. It exports one function, `describe`, which takes nothing and returns its manifest as JSON. The host calls it right after loading the module.

```rust
use blossom_plugin::{FnResult, Json, PluginManifest, plugin_fn};

#[plugin_fn]
pub fn describe() -> FnResult<Json<PluginManifest>> {
    Ok(Json(PluginManifest { display_name: "Weather".to_owned() }))
}
```

## Sandbox

The host creates each plugin without WASI and without host functions. A plugin can compute; it cannot read files, open sockets or start processes. Every capability a plugin gains later is a host function added on purpose, and a decision to record.

## What is missing

Everything beyond loading: where plugins are installed and discovered, which extension points exist (indicators, commands, panels), which host functions a plugin may call, how a plugin's output reaches the notch state, and versioning of the contract. These need a specification from the owner before work starts. See the roadmap.

## Build note

The SDK cannot link a native test binary, because the Extism imports only exist inside a WASM host. Its crate disables unit tests and doc tests. Test a plugin by loading it through the host.
