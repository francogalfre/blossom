# Linear

A Blossom plugin that shows the open issues of Linear assigned to you, read with a personal API key that Blossom keeps in the Keychain and the plugin never sees.

| Contribution | What it shows |
|---|---|
| Indicator | `Linear` and how many open issues are assigned to you, with `+` when there are more than 50; or `Needs the network`, `Needs its token`, `Unreachable`, `Unreadable` |
| Panel | The first 20, each with its title and its identifier, such as `ENG-412`, and Refresh |

## What it reaches

It asks for the network to one host, `api.linear.app`, to send data to it, for a credential for it of the kind `authorization`, and to send with that credential. It sends one request, always the same, a `POST` to `https://api.linear.app/graphql` with this body:

```json
{"query":"query { viewer { assignedIssues(first: 50, filter: { state: { type: { nin: [\"completed\", \"canceled\"] } } }) { nodes { identifier title } pageInfo { hasNextPage } } } }"}
```

Nothing you type, no setting and nothing it read goes into it. Linear's GraphQL API takes every query by `POST`, so reading your issues needs the switch "Sending with its token". With it on, the plugin could send Linear any request your key allows; it sends only the query above, and the key should allow no more than reading.

Of the answer it keeps the identifier and the title of each issue, made plain: printable ASCII only, every other character a space.

The header follows "Authentication" of [Linear's GraphQL documentation](https://linear.app/developers/graphql): a personal key goes as `Authorization: <API_KEY>`, and the endpoint is `https://api.linear.app/graphql`. The answer is read in the shape of GraphQL connections, `data.viewer.assignedIssues.nodes` and `pageInfo.hasNextPage`, and an error as GraphQL errors in `errors`, as that page says. The fixtures in `fixtures` are written by hand in that shape.

## Not verified with real data

No real key was used and Linear was never called while building it. What the documentation does not say, the exact answer to a missing key and whether a personal key can be made read-only, was not checked. "Trying it by hand" below is the check.

## Build, test and install

```sh
cargo build --package blossom-linear --target wasm32-unknown-unknown --release
cargo test --package blossom-linear
```

The tests load the plugin through the real host with a recorded network and a token kept in memory: they show that the header arrives only with the grant to send with it, that nothing the plugin answers carries the token, and that without it the plugin says what it needs.

## Trying it by hand

1. In Linear, open Settings, then Security & access, and create a personal API key. If Linear offers a choice of access, choose read only.
2. Add the plugin from `target/wasm32-unknown-unknown/release/blossom_linear.wasm`. Hover the ear: the chip says `Needs the network`.
3. Turn on its network. Under "Token for api.linear.app", paste the key and press Keep: "A token is kept" shows in the field. The chip says `Needs its token`, since the query is a `POST`.
4. Read the sentence under "Sending with its token", then turn it on. Open peek: the chip says `Linear` and how many issues are assigned to you; open its panel from the command bar and compare it with "My issues" in Linear.
5. Turn "Sending with its token" off: the chip says `Needs its token` again. Press Delete: the field says "No token kept", and Keychain Access no longer lists `Blossom plugin credential` for `linear api.linear.app`.
6. With a token kept, lock the Mac and wake it: no dialog appears. Remove the plugin: its Keychain item is gone.
