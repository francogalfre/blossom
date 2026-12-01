# Writing a plugin

How to write a Blossom plugin from an empty folder to a module installed from the Plugins pane, in Rust with the SDK. The example all the way through is `plugins/status`, which says whether GitHub, Claude and OpenAI are working. The contract itself, every limit and every refusal, is in [architecture/plugins.md](architecture/plugins.md); this guide links there instead of repeating it.

## What a plugin is, and is not

A plugin is a WebAssembly module that describes up to three things, and Blossom draws them:

| Contribution | Where it shows |
|---|---|
| An indicator | A neutral chip at the foot of peek: a label and a value |
| Commands | A group of its own in the command bar |
| A panel | A panel of the notch, built from four kinds of block |

The rules that shape every plugin, from [decisions/contributions.md](decisions/contributions.md):

- **It describes, Blossom draws.** No markup, no image, no color, no font. The panel is rows, chips, a code block and buttons.
- **Never in the ear.** The ear belongs to agents. A plugin has no way into it.
- **It never acts by itself.** It has no timer and cannot call the host: the host asks it when the user opens peek, picks a command or opens its panel, see [decisions/asking.md](decisions/asking.md).
- **It asks for what it needs, and works without it.** It starts with nothing. The network and files are capabilities the manifest asks for and the user grants, one by one, in settings. Until then every call to the host answers `not_granted`, and a good plugin says what it is missing instead of failing.

Anything that drives an agent is an adapter, not a plugin.

## The crate

A plugin is a crate of the workspace under `plugins/`, one word for its folder. `plugins/status/Cargo.toml`:

```toml
[package]
name = "blossom-status"
description = "Blossom plugin: the public status of the services a developer depends on."
version.workspace = true
edition.workspace = true
license.workspace = true
repository.workspace = true
publish.workspace = true

[lib]
crate-type = ["cdylib"]
test = false
doctest = false

[dependencies]
blossom-plugin.workspace = true
serde.workspace = true
serde_json.workspace = true

[dev-dependencies]
blossom-harness.workspace = true
```

`cdylib` makes a `.wasm` file. The SDK cannot link a native test binary, so the library has no unit tests: a plugin is tested through the host, below. `serde` and `serde_json` are there only because this plugin reads JSON; a plugin that does not, leaves them out.

Its `package.json` joins it to the build of the repository, so `bun run build`, `bun run lint`, `bun run test` and `bun run format` reach it:

```json
{
  "name": "@blossom/status",
  "private": true,
  "scripts": {
    "build": "cargo build --package blossom-status --target wasm32-unknown-unknown",
    "lint": "cargo clippy --package blossom-status --target wasm32-unknown-unknown -- -D warnings && cargo clippy --package blossom-status --tests -- -D warnings && cargo machete .",
    "format": "cargo fmt --package blossom-status",
    "test": "cargo test --package blossom-status"
  },
  "dependencies": { "@blossom/plugin": "workspace:*" },
  "devDependencies": { "@blossom/harness": "workspace:*" }
}
```

`rust-toolchain.toml` lists `wasm32-unknown-unknown`, so the pinned toolchain has the target; nothing is installed globally. Run `bun install` once after adding the folder, and the workspace and `Cargo.toml` pick it up through `plugins/*`.

## The plugin

The library compiles only for WebAssembly, so a native build of the workspace still links:

```rust
#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]
```

A plugin is a type with a default value that implements `blossom_plugin::Plugin`, handed to `blossom_plugin::plugin!`, which exports the four functions the host calls. The value lives as long as the module stays loaded, so a plugin may remember things between calls, and starts from its default whenever the host loads it again: after a grant, after a failure, after it was turned off. Never count on it.

```rust
#[derive(Default)]
struct Status {
    checked: Option<Vec<Health>>,
}

impl Plugin for Status {
    fn describe(&self) -> PluginManifest { … }
    fn indicator(&mut self) -> Option<Indicator> { … }
    fn command(&mut self, command_identifier: &str) -> Option<Panel> { … }
    fn panel(&mut self) -> Option<Panel> { … }
}

blossom_plugin::plugin!(Status);
```

Only `describe` is required. The host never asks for what the manifest does not declare.

## The manifest

`describe` returns the manifest; here it is written out, where the source keeps the names in constants. The host calls it right after loading the module, also for a plugin that is off, and refuses it whole if any text breaks a limit.

```rust
fn describe(&self) -> PluginManifest {
    PluginManifest {
        contract_version: CONTRACT_VERSION,
        display_name: "Status".to_owned(),
        logo: None,
        contributions: Contributions {
            has_indicator: true,
            commands: vec![Command {
                command_identifier: "refresh".to_owned(),
                title: "Refresh".to_owned(),
            }],
            has_panel: true,
        },
        permissions: Permissions {
            network: Some(NetworkPermission {
                hosts: vec![
                    "www.githubstatus.com".to_owned(),
                    "status.claude.com".to_owned(),
                    "status.openai.com".to_owned(),
                ],
            }),
            files: None,
        },
    }
}
```

- `display_name` is what settings, the command bar and the panel call it. The tile is a neutral one with its initials, or its `logo`, path data of one color.
- A `command_identifier` is lowercase letters, digits, `.`, `_` and `-`, 64 at most, and means something only to the plugin.
- The manifest carries no identifier: the host names the plugin after its file.

## The contributions

**The indicator** is a label and a value, 32 characters each, or `None` to show no chip. It is asked when the user opens peek, at most once a minute. Status reads the three pages there and says how many have an incident:

```rust
fn indicator(&mut self) -> Option<Indicator> {
    let healths = self.check();
    Some(Indicator {
        label: "Status".to_owned(),
        value: summary(healths),
    })
}
```

**A command** runs when the user picks it in the command bar or presses a button that names it. It answers with nothing, or with a panel, which opens if the panel of the plugin is open or nothing else was opened since. Status reads the pages again and answers with its panel.

**The panel** is a title, an optional second line and blocks:

| Block | In Rust |
|---|---|
| Rows, each a title, an optional second line and an optional value | `Block::Rows { rows }` |
| Neutral chips, each a label | `Block::Chips { chips }` |
| A code block, the only text that may hold several lines | `Block::Code { text }` |
| Buttons, each a label and a command of this plugin | `Block::Buttons { buttons }` |

```rust
Some(Panel {
    title: "Status".to_owned(),
    subtitle: Some("From the public status pages".to_owned()),
    blocks: vec![
        Block::Rows { rows },
        Block::Buttons {
            buttons: vec![Button {
                label: "Refresh".to_owned(),
                command_identifier: "refresh".to_owned(),
            }],
        },
    ],
})
```

## Text, and what the host refuses

Every text is one plain line within its limit: 128 characters for a title, a subtitle, a label or a value, 32 for the indicator, 8 192 for a code block, 32 items in a list. The host refuses an answer whole when one text holds a control character, a character that reorders or hides text, or too many stacked marks, and the plugin is then unavailable until it answers well. Nothing is cut to fit.

So never send text you read from a file or a server as it is. Either say it in your own words, as status does with the indicator of each page, or pass it through `blossom_plugin::text::line(text, length)`, which keeps letters, digits and ASCII punctuation, joins the rest into single spaces and cuts it, as `plugins/todos` does with a file name and a line.

## Permissions

A plugin asks for a capability in its manifest with the scope it needs, and nothing more:

| Capability | The manifest asks with | The SDK calls |
|---|---|---|
| Network | `hosts`, exact names with no scheme or port | `network::get(url, headers)`: a `GET` over `https` on port 443 |
| Files | `paths` under the home folder, written `~/…` | `files::read_text(path)`, `files::read_window(path, from)`, `files::entries(path)` |

Each call answers with the result or a `Refusal`: `NotGranted` until the user grants it, `NotAllowed` outside the scope, `TooLarge` past 1 MiB, `Failed` otherwise. Handle all four. Status turns `NotGranted` into "Needs the network" and every other refusal into "Unreachable", and never panics: a panic makes the plugin unavailable and loads it again.

A plugin cannot choose a folder. One that should look at a folder the user picks asks for a fixed path, and the user puts a link there, as `plugins/branch` and `plugins/todos` do with `~/.config/blossom/branch` and `~/.config/blossom/todos`; the host follows the link and keeps the plugin inside where it leads.

A plugin that asks for both capabilities can send what it reads to the hosts it asks for, and settings says so to the user. Ask for both only when the plugin cannot work otherwise.

## Limits

A call has 2 seconds, about 2 000 000 000 instructions and 16 MiB of memory; past any of them it is cut off and the plugin is unavailable until its next answer. A request of the network shares those 2 seconds. Keep each call bounded by what it reads, not by what it finds:

- `plugins/todos` stops at 1 000 folders, 2 000 files, 8 MiB and 12 levels, and adds `+` to its count when it stopped.
- `plugins/usage` reads only the logs of one day, back from their end, at most 8 MiB.

Measure on the worst input you can build, and keep a wide margin: a test build of the host is several times slower than the app.

## Testing it through the host

A plugin is tested as Blossom runs it: built optimized for WebAssembly, loaded by the real host, asked with a scope the test grants. `blossom-harness` does that. A test in `plugins/status/tests/status.rs`:

```rust
#[test]
fn without_the_network_it_reaches_nothing_and_says_what_it_needs() {
    let home = TemporaryFolder::new("status");
    let network = Arc::new(Recorded::new(recorded_pages()));
    let status = LoadedPlugin::start("blossom-status", home.path(), Arc::clone(&network));

    assert_eq!(
        status.ask(Question::Indicator, &Access::default()),
        Ok(Answer::Indicator(Some(Indicator {
            label: "Status".to_owned(),
            value: "Needs the network".to_owned(),
        })))
    );
    assert!(network.asked().is_empty());
}
```

- `TemporaryFolder` is the home folder of the test, under the temporary folder of the system; make the files a plugin reads there, and links out of it to prove it stays in.
- `Recorded` answers the network with responses recorded once, by address, after the host checked the address against the grant and the size; it never reaches the network. Record a real answer once with `curl` and keep it in `fixtures`.
- `Access` is the scope the test grants: `Access::default()` grants nothing.

Test at least: the manifest asks for exactly what it should; without a grant it reaches nothing and says so; with it, it answers right on fixtures; and hostile input, a file too large, binary, a link out of the folder, broken JSON, an answer too large, leaves it answering and inside its scope.

`bun run test` runs the tests of every plugin.

## Installing it

```sh
cargo build --package blossom-status --target wasm32-unknown-unknown --release
```

In Blossom, open settings with `⌘,`, choose Plugins, then "Add plugin", and pick `target/wasm32-unknown-unknown/release/blossom_status.wasm`. Blossom checks the module, copies it into its folder of plugins as `blossom-status` and turns it on. Turn on its network next to the hosts it lists. Hover the notch to see its chip, and find "Refresh" and "Open its panel" in the command bar.

A module that cannot be added stays under the list with why; [troubleshooting.md](troubleshooting.md) lists the usual reasons.

## The four plugins

| Plugin | Asks for | Shows |
|---|---|---|
| [`plugins/status`](../plugins/status/README.md) | The network, three status pages | Whether GitHub, Claude and OpenAI work |
| [`plugins/branch`](../plugins/branch/README.md) | Files, one linked repository | Its branch, from `.git/HEAD` |
| [`plugins/todos`](../plugins/todos/README.md) | Files, one linked folder | Its `TODO` and `FIXME` marks |
| [`plugins/usage`](../plugins/usage/README.md) | Files, the logs of Claude Code | The tokens of its latest day, by project |
