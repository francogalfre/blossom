# Plugins

A plugin is a WASM module that runs inside Blossom. Plugins are meant for small additions: an indicator, a command, a panel. Anything that drives an agent is an adapter, not a plugin; see [protocol.md](protocol.md).

Only the host interface exists. No plugin is loaded by the running app yet.

## What exists

| Piece | Where | State |
|---|---|---|
| Port | `PluginHost` in `crates/application/src/ports` | declared |
| Host | `ExtismPluginHost` in `crates/infrastructure/src/plugin` | loads a module and reads its manifest |
| Contract | `PluginManifest` in `crates/protocol` | display name and an optional logo |
| SDK | `sdks/plugin` | re-exports the contract, with the logo, and the Extism entry points |

The host is not wired into the composition root. Nothing calls it.

## Contract

A plugin is a `cdylib` built for `wasm32-unknown-unknown`. It exports one function, `describe`, which takes nothing and returns its manifest as JSON. The host calls it right after loading the module.

```rust
use blossom_plugin::{FnResult, Json, Logo, PluginManifest, plugin_fn};

#[plugin_fn]
pub fn describe() -> FnResult<Json<PluginManifest>> {
    Ok(Json(PluginManifest {
        display_name: "Weather".to_owned(),
        logo: Some(Logo::Path("M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20z".to_owned())),
    }))
}
```

The manifest is JSON with `camelCase` keys: `displayName`, and `logo`.

### The logo

`logo` is optional. It is the same field as in the manifest of an agent, with the same two forms and the same check; [protocol.md](protocol.md) describes them under `initialize`.

```json
{ "displayName": "Netlify", "logo": { "catalog": "netlify" } }
```

```json
{ "displayName": "Weather", "logo": { "path": "M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20z" } }
```

A logo the host cannot use is dropped and the plugin is still loaded: path data that is not path data, a name that is not one lowercase word, both forms at once, or a form the host does not know. The manifest itself must still be JSON the host can read. The host returns the logo with the description of the plugin. Nothing draws it: plugins have no surface yet, and when they get one the logo goes in a tile like the logo of an agent, as [../design/logos.md](../design/logos.md) says. A tile needs two colors, and the manifest of a plugin has none yet; that is a question in [../roadmap/README.md](../roadmap/README.md).

## Sandbox

The host creates each plugin without WASI and without host functions. A plugin can compute; it cannot read files, open sockets or start processes. Every capability a plugin gains later is a host function added on purpose, and a decision to record.

## What is missing

Everything beyond loading: where plugins are installed and discovered, which extension points exist (indicators, commands, panels), which host functions a plugin may call, how a plugin's output reaches the notch state, and versioning of the contract. These need a specification from the owner before work starts. See the roadmap.

## Build note

The SDK cannot link a native test binary, because the Extism imports only exist inside a WASM host. Its crate disables unit tests and doc tests. Test a plugin by loading it through the host.
