# blossom-plugin

The Rust SDK for Blossom plugins: the `Plugin` trait, the `plugin!` macro that exports it, the types of the contract, the host functions `network` and `files`, and `text::line` to make text a plugin read safe to show.

To write a plugin, follow [the guide](../../documentation/plugins.md). The contract, its limits and its refusals are in [architecture/plugins.md](../../documentation/architecture/plugins.md). A plugin is tested through the real host with `sdks/harness`.
