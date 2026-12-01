# Template

A Blossom plugin that says it is ready. Say here, in one or two sentences, what it shows and why someone would install it.

| Contribution | What it shows |
|---|---|
| Indicator | `Template` and `Ready` |
| Panel | One row, `Ready`, with the state of a stage that completed |

It has no command.

## What it asks for

Nothing: it reaches no file and no host. A plugin that needs the network or files lists here every host and every path its manifest asks for, why it needs each, and what it says until the user turns it on in the Plugins pane of settings. A plugin that needs an account declares a token for its one host under `credentials` of `network`; Blossom adds it to the requests and the plugin never sees it, as the guide and [the decision](../../documentation/decisions/credentials.md) say. Name here the host, the header and whether it posts with it.

## What it reads

Nothing. Name here every file it reads under its paths, which part of each it keeps, and what it never reads, such as a hidden file beside them.

## What it sends, and to whom

Nothing. Name here every request it makes: the address, the headers of its own, and what of the files it read, if anything, goes in it. A plugin that sends anything it read names the host in `sends` of its manifest, as the guide says.

## Limits

It does no work that grows with what it reads. Say here what bounds each call: how many files, folders, bytes, lines or requests at most, and what it shows when a limit stops it.

## Build, test and install

```sh
cargo build --package blossom-template --target wasm32-unknown-unknown --release
cargo test --package blossom-template
```

The tests load the plugin through the real host and run the battery every plugin passes. To install it, open the Plugins pane of settings, choose "Add plugin" and pick `target/wasm32-unknown-unknown/release/blossom_template.wasm`. It is added as `blossom-template`, on.

## Trying it by hand

1. Add the plugin and hover the ear: the chip says `Template` and `Ready`.
2. Open the command bar, type `template` and pick "Open its panel": the panel shows `Ready` with a green check.
