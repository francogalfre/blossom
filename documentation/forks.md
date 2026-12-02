# Forks and the name Blossom

The code of Blossom is under the MIT license: anyone may fork it, change it and ship what they built. The name Blossom and its icon are not part of that license. They tell people that a build comes from this project, and they keep doing that only if forks use their own.

## What a fork may do

- Keep the code, change it and distribute it, with the copyright notice and the text of the license, as the MIT license asks.
- Say what it is: "a fork of Blossom" or "based on Blossom", in its README, its About pane and its release notes.
- Build this repository unchanged and pass that build on, under the name Blossom, as long as nothing in it was changed.

## What a fork changes before it ships a build

A build that differs from this repository is a different app, and must not be mistaken for Blossom by people or by macOS.

| What | Where it is set today | Why |
|---|---|---|
| The name | `apps/macos/project.yml`, the String Catalog and the documentation | People must not take the fork for this project |
| The icon and the mark | [design/icon.md](design/icon.md) and their sources | Same reason; they stand for this project |
| The bundle identifier | `dev.blossom` and `dev.blossom.macos` in `apps/macos/project.yml` | macOS keys login items, the Keychain and settings by it; two apps with one identifier overwrite each other |
| The folder of its data | `~/Library/Application Support/Blossom`, where the app, the hooks and the adapters look | The two would share one configuration, one set of plugins and one socket per agent |
| The Keychain service | `Blossom plugin credential` | The two would read each other's tokens |
| The signing identity | Ad hoc today; see [decisions/signing.md](decisions/signing.md) | A build signed as this project's would claim to be it |
| The update feed and its key | Not set up yet; see [decisions/distribution.md](decisions/distribution.md) | A fork's users must get the fork's updates, signed by the fork |
| The catalog address and its keys | `CATALOG_ADDRESS` in `crates/bridge/src/core.rs`, and `crates/infrastructure/src/catalog/keys.rs` | A fork that publishes plugins signs its own catalog; it never ships this project's key as its own |

## What a fork may not do

- Call itself Blossom, or use a name or an icon close enough to be taken for it.
- Suggest that this project made, reviewed or endorses it.
- Publish to this project's catalog or update feed, or sign with its keys.

The logos of other products that Blossom shows are not this project's to give; their terms are in [trademarks.md](trademarks.md).
