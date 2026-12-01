# @blossom/javascript

The SDK for Blossom plugins written in JavaScript or TypeScript and run by the engine of JavaScript that Blossom brings: `plugin`, which turns four functions into the four exports, the types of the contract, the host functions `network`, `files`, `clock` and `settings`, `text.line` to make text a plugin read safe to show, and `parse` to read JSON without throwing.

- `generated/contract.ts` is written by `bun run generate` from the JSON Schema of the contract, `crates/protocol/generated/plugin.json`, through `sdks/schema`, the reader the SDK in AssemblyScript uses too: every type, its limits and its enumerations. It is never edited or committed.
- `tools/build.ts` is the command `blossom-javascript`, which a plugin runs as its `build`: it bundles `source/index.ts`, or `source/index.js`, and every package it imports into the one file `blossom.module` of its `package.json` names, with Bun, for a browser and as an ES module, and refuses a bundle Blossom would refuse.
- `examples/status` and `examples/manifest` are `plugins/status` and `plugins/manifest` written again with this SDK; `sdks/parity` loads each pair through the real host and checks they answer the same; `fixtures` holds the plugins that break the battery on purpose and the one the parity of numbers loads; `template` is what `bun run plugin <name> javascript` copies.

To write a plugin, follow [the guide](../../documentation/plugins.md), section "Writing it in JavaScript". The contract, its limits and its refusals are in [architecture/plugins.md](../../documentation/architecture/plugins.md); why Blossom brings the engine is in [decisions/javascript.md](../../documentation/decisions/javascript.md).
