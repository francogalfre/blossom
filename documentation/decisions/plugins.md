# In-process extensions are WASM plugins

**Status:** accepted

## Context

Small additions such as an indicator or a command should not need a separate process or a release of the app. Native plugins would run with all the rights of the app.

## Decision

Plugins are WASM modules hosted with Extism. A plugin starts with no WASI and no host functions. Each capability it gains later is a host function added on purpose.

## Consequences

- A plugin cannot touch the system unless the host lets it.
- Plugins can be written in any language Extism supports.
- Extism brings a large dependency tree into the core and lengthens its build.
- The extension points are specified in [contributions.md](contributions.md) and [contract.md](contract.md).
- Rejected: dynamic libraries, and running plugins as adapters.
