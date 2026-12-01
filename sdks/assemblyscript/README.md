# @blossom/assemblyscript

The SDK for Blossom plugins written in [AssemblyScript](https://www.assemblyscript.org), a language with the syntax of TypeScript that compiles to WebAssembly without an interpreter: the `Plugin` class, `register` and the four exports, the types of the contract, the host functions `network`, `files`, `clock` and `settings`, `text.line` to make text a plugin read safe to show, and `parse` to read JSON.

- `generated/contract.ts` is written by `bun run generate` from the JSON Schema of the contract, `crates/protocol/generated/plugin.json`: every class, its fields, its limits and how it is written and read as JSON. It is never edited or committed.
- `tools/build.ts` is the command `blossom-assemblyscript`, which a plugin runs as its `build`: it compiles `assembly/index.ts` of the plugin, moves the start function of AssemblyScript into the first call of each export, names the imports of the host, refuses any other import, and writes the module `blossom.module` of its `package.json` names.
- `examples/status` and `examples/manifest` are `plugins/status` and `plugins/manifest` written again with this SDK; `parity` loads each pair through the real host and checks they answer the same; `fixtures/memory` proves the answers of the host are freed; `template` is what `bun run plugin <name> assemblyscript` copies.

To write a plugin, follow [the guide](../../documentation/plugins.md), section "Writing it in TypeScript". The contract, its limits and its refusals are in [architecture/plugins.md](../../documentation/architecture/plugins.md); why this language and not JavaScript is in [roadmap/typescript.md](../../documentation/roadmap/typescript.md).
