# Writing a plugin

How to write a Blossom plugin from one command to a module installed from the Plugins pane, in Rust with the SDK; [Writing it in TypeScript](#writing-it-in-typescript) says what changes for a plugin written in AssemblyScript. The example all the way through is `plugins/status`, which says whether GitHub, Claude and OpenAI are working. This guide is the order of the steps; the contract itself, every limit and every refusal, is in [architecture/plugins.md](architecture/plugins.md), and each step links to the part it relies on.

## What a plugin is, and is not

A plugin is a WebAssembly module that describes up to three things, and Blossom draws them:

| Contribution | Where it shows |
|---|---|
| An indicator | A neutral chip at the foot of peek: a label and a value |
| Commands | A group of its own in the command bar |
| A panel | A panel of the notch, built from six kinds of block |

The rules that shape every plugin, from [decisions/contributions.md](decisions/contributions.md):

- **It describes, Blossom draws.** No markup, no image, no color, no font. The panel is rows, chips, a code block, buttons, meters and links.
- **Never in the ear.** The ear belongs to agents. A plugin has no way into it.
- **It never acts by itself.** It has no timer of its own and cannot start a call: the host calls it when the user opens peek, picks a command or opens its panel, and only during such a call can it use the network or files. A plugin of version 2 the user granted Alerts may ask to be woken once at a time it sets; see [Timers, alarms, alerts and a kept text](#timers-alarms-alerts-and-a-kept-text) and [decisions/asking.md](decisions/asking.md).
- **It asks for what it needs, and works without it.** It starts with nothing. The network and files are capabilities the manifest asks for and the user grants, one by one, in settings. Until then every function of the host answers `not_granted`, and a good plugin says what it is missing instead of failing.

Anything that drives an agent is an adapter, not a plugin. `plugins/tally`, the sample of the contract, reaches nothing; the plugins at the end of this guide are the ones to copy from, `plugins/status` for the network and `plugins/manifest`, whose grant is the narrowest, for files.

## Starting it

```sh
bun run plugin tides
bun install
bun run index
cargo test --package blossom-tides
```

`bun run plugin <name>` copies `sdks/template` into `plugins/<name>` and puts the name wherever the template says `template` or `Template`: the crate `blossom-<name>`, the workspace `@blossom/<name>`, the display name, the type `<Name>Plugin`, the README and `tests/<name>.rs`. The name is one lowercase word of letters and digits; it refuses a keyword of Rust and a name a package of the workspace already has, such as `harness` or `claude`. What it writes builds, passes the battery and, once `bun run index` lists it, the lint every plugin passes, below: a plugin that asks for nothing, with an indicator and a panel that say `Ready`. Cargo finds the crate through `plugins/*` at once; `bun install` adds it to the workspaces of Bun, and the change that adds a plugin carries `bun.lock` and `Cargo.lock` as they come out. The template is a crate of the workspace too, so it is built, linted and tested with the plugins and cannot fall behind the SDK.

From there, the rest of this guide is what to change: the description in `Cargo.toml`, the manifest, the contributions, the permissions with what the plugin says without them, the tests, and each section of the README, which says in its own words what goes in it. Every section must stay: what it shows, what it asks for, what it reads, what it sends and to whom, its limits, how to build and install it, and how to try it by hand. Nothing checks that the words of the template were replaced: the description and the README as it writes them pass every check, so a review reads them. The plugins written before the template say the same things under headings of their own, such as "What it reaches".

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

`rust-toolchain.toml` lists `wasm32-unknown-unknown`, and `bun run bootstrap` installs the pinned toolchain with it, see [contributing.md](contributing.md). Run `bun install` once after adding the folder; the workspaces of Bun and Cargo pick it up through `plugins/*`. `bun run plugin` writes both files.

## The plugin

The library compiles only for WebAssembly, so a native build of the workspace still links:

```rust
#![cfg(target_family = "wasm")]
#![deny(unused, dead_code)]
```

A plugin is a type that has a default value and is `Send`, implements `blossom_plugin::Plugin`, and is handed to `blossom_plugin::plugin!`, which exports the four functions the host calls and keeps the value in a static. The value lives as long as the module stays loaded, so a plugin may remember things between calls, and starts from its default whenever the host loads it again: after a grant, after a failure, after it was turned off. Never count on it. See "Writing a plugin" in [architecture/plugins.md](architecture/plugins.md).

```rust
use blossom_plugin::{
    Block, Button, CONTRACT_VERSION, Command, Contributions, Indicator, NetworkPermission, Panel,
    Permissions, Plugin, PluginManifest, Row,
};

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

`describe` returns the manifest; here it is written out, where the source keeps the names in constants. The host calls it right after loading the module, also for a plugin that is off, and refuses it whole if any part breaks the contract, see "The manifest" in [architecture/plugins.md](architecture/plugins.md).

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
                sends: Vec::new(),
                credentials: Vec::new(),
                sends_with_credential: Vec::new(),
            }),
            files: None,
        },
        settings: Vec::new(),
    }
}
```

- `display_name` is what settings, the command bar and the panel call it. The tile is a neutral one with its initials, or its `logo`, whose two forms are described under `initialize` in [architecture/protocol.md](architecture/protocol.md).
- A `command_identifier` only has to mean something to the plugin; its form is in "The manifest" of the architecture.
- The manifest carries no identifier: the host names the plugin after its file.

## The contributions

**The indicator** is a label and a value, or `None` to show no chip. The host asks for it when the user opens peek and the indicator is stale: once the interval of the theme passed, after one of its commands ran, after the user granted or revoked one of its capabilities, or after it failed; see "Fresh and stale" in [architecture/plugins.md](architecture/plugins.md). So the interval is not a rate limit: status, whose own Refresh makes it stale, reads the three pages each time it is asked; a plugin whose service limits it keeps its own budget, see Limits. It says how many have an incident:

```rust
fn indicator(&mut self) -> Option<Indicator> {
    let healths = self.check();
    Some(Indicator {
        label: "Status".to_owned(),
        value: summary(healths),
    })
}
```

**A command** runs when the user picks it in the command bar or presses a button that names it. It answers with nothing, or with a panel, which opens only as "The panel" of the architecture says. Status reads the pages again and answers with its panel.

**The panel** is a title, an optional second line and blocks:

| Block | In Rust |
|---|---|
| Rows, each a title, an optional second line, an optional value and an optional state | `Block::Rows { rows }` |
| Neutral chips, each a label | `Block::Chips { chips }` |
| A code block, the only text that may hold several lines | `Block::Code { text }` |
| Buttons, each a label and a command of this plugin | `Block::Buttons { buttons }` |
| Meters, each a label, an optional value and an optional progress | `Block::Meters { meters }` |
| Links, each a label and the address of a page to open | `Block::Links { links }` |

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

A block of rows, chips, buttons, meters or links holds one item at least: when there is nothing to list, send a chip that says so, as `plugins/todos` does with "No TODO or FIXME", or leave the block out.

**A state** is one of the five of a stage, `StageStatus::Pending`, `InProgress`, `Completed`, `Failed` or `Skipped`, set on a `Row` as `status`; Blossom draws it with the status icon of detail. `plugins/status` gives a service that works `Completed` and one with an incident `Failed`, and leaves the others without a state. There is no state for "needs you": that belongs to requests. A Blossom from before states draws the row without its icon, so say the state in words too, in the value, where it matters.

**A meter** is a `label`, a `value` in words and a `progress`, `Progress { completed, total }`: `total` above zero and `completed` not past it, or the host refuses the answer. Without a progress the amount is not known, and the bar is drawn at half strength. `plugins/usage` gives each project a meter of its share of the day; it adds with `saturating_add`, so numbers at their limits never wrap, and keeps `completed` at most `total`.

**A link** is a `label` and a `url` that opens in the browser when the user picks it. Its host must be one the plugin has for that call: asked for under `hosts` and granted. Show a link only once the network answered, as `plugins/status` and `plugins/releases` do: without the grant, or with a grant from before the manifest asked for its host, the answer is refused whole. The address is shown whole, so put nothing in it the user should not read: `plugins/releases` builds `https://github.com/<owner>/<name>/releases/latest` from the repository it checked, and asks for `github.com` next to `api.github.com` for it. A plugin of version 2 that only links to a host, and never sends it a request, names it under `links` instead, beside `network`: `plugins/reviews` asks for `api.github.com` and links to `github.com`. A host under `links` is reached by no request and takes no token, and its links open only while some host of the network is granted, so a plugin that keeps a token is not made to declare one for a host it only links to. The rules are under "The panel" in [architecture/plugins.md](architecture/plugins.md).

## Text, and what the host refuses

Every text has a length it may not pass and must be plain, one line with something to read in it; the limits and the rule are in "Limits" of [architecture/plugins.md](architecture/plugins.md). The host refuses an answer whole when one text breaks them, and the plugin is unavailable until it answers well. Nothing is cut to fit.

So never send text you read from a file or a server as it is. Either say it in your own words, as status does with the indicator of each page, or pass it through `blossom_plugin::text::line(text, length)`, which keeps printable ASCII, makes everything else a space, joins the spaces and cuts it to the length, as `plugins/todos` does with a file name and a line. Check what is left: a text made only of spaces becomes `None`.

Cut text you checked yourself too: a name that passes the rules of npm may be 214 characters, past the 128 of a title. Never cut a value that means something, such as a version or a date, into another that reads as true: leave it out instead. `plugins/releases` refuses a version past 32 characters, and when the name, the version and the date do not fit in the 32 of an indicator it leaves out the date, then the name.

## Permissions

A plugin asks for a capability in its manifest with the scope it needs, and nothing more:

| Capability | The manifest asks with | The SDK calls |
|---|---|---|
| Network | `hosts`, the exact names of the hosts, and `sends`, those it posts to | `network::get(url, headers)`, `network::get_answering(url, headers, names)`, `network::post(url, headers, content_type, body)` |
| Files | `paths` under the home folder, written `~/…`, and `folders` the user chooses, read as `@name/…` | `files::read_text(path)`, `files::read_window(path, from)`, `files::entries(path)` |
| Alerts, version 2 | `alerts: true` | `alarm::set(at)`, `alarm::clear()`, and the method `wake` |
| Links only, version 2 | `links`, the exact names of hosts it links to and never reaches | nothing: a `Block::Links` whose host is one of them, while its network is granted |

What each function reaches, and the four refusals it answers with, are in "Permissions" of [architecture/plugins.md](architecture/plugins.md). Handle every refusal. Status turns `NotGranted` into "Needs the network" and every other refusal into "Unreachable", and never panics: a panic makes the plugin unavailable and loads it again. An answer of `network::get` is a status and a body; `network::get_answering` adds the headers it names, see Limits; a redirect is a status of its own, never followed.

**A folder the user chooses.** A plugin that should look at a folder of the user's choice names it in `folders`, next to `paths`, and reads inside it by that name, `@repository/.git/HEAD`. `plugins/branch` asks:

```rust
files: Some(FilesPermission {
    paths: Vec::new(),
    folders: vec![FolderPermission {
        name: "repository".to_owned(),
        title: "Repository".to_owned(),
    }],
}),
```

The Plugins pane shows "Choose…" next to the title, and the folder the user picks there is the grant: until then `files::read_text("@repository/.git/HEAD")` answers `NotGranted`, so say what is missing, as branch does with "Choose a repository". The host keeps the plugin inside the folder, follows no `..`, refuses a link that leads out of it, and never tells the plugin where the folder is, though a file inside may. A folder grants every file in it. See [decisions/folders.md](decisions/folders.md).

**Sending.** A service that only answers a `POST`, such as a GraphQL API, is reached with `network::post(url, headers, "application/json", body)`, and only for a host the manifest also names in `sends`:

```rust
network: Some(NetworkPermission {
    hosts: vec!["api.linear.app".to_owned()],
    sends: vec!["api.linear.app".to_owned()],
    credentials: Vec::new(),
    sends_with_credential: Vec::new(),
}),
```

The pane says "Sends data to api.linear.app" under the switch. The body is JSON of 64 KiB at most, the type is `application/json` and set by the host, and every other rule of the network holds; a host not in `sends` answers `NotAllowed`. In a test, `Recorded::sent` gives the method, the type and the body of every request, to show what a plugin sends and where. See [decisions/sending.md](decisions/sending.md).

**A token.** A service that needs an account gets its token from Blossom, never from the plugin. Declare it per host, and, if the plugin must `POST` with it, ask to send with it:

```rust
network: Some(NetworkPermission {
    hosts: vec!["api.linear.app".to_owned()],
    sends: vec!["api.linear.app".to_owned()],
    credentials: vec![CredentialPermission {
        host: "api.linear.app".to_owned(),
        kind: CredentialKind::Authorization,
    }],
    sends_with_credential: vec!["api.linear.app".to_owned()],
}),
```

The decision is [decisions/credentials.md](decisions/credentials.md). The user types the token in the Plugins pane and the Keychain keeps it; Blossom adds the header to a request to that host after every check, to a `GET` always and to a `POST` only once the user turned on "Sending with its token", which is off until then. The plugin cannot read it, set `authorization` or `x-api-key` itself, or ask for them back. A plugin that declares a credential may ask for no other host, so an answer that carries the token has nowhere else to go. Without a token, or without that switch, the request goes without one and the service refuses it: say "Needs its token", as `plugins/linear` does. Keep the body of a request with a token constant, or built only from what you declare, and ask for the least: the user is told that with the switch on the plugin can do whatever the token allows. In a test, `LoadedPlugin::keep_credential(host, token)` keeps one in memory, `Access::credentials` and `Access::sends_with_credential` grant it, and `Recorded::sent` shows the headers that arrived. See [decisions/credentials.md](decisions/credentials.md).

**The time** needs no permission: `blossom_plugin::clock::now()` answers with the seconds since 1970 in UTC and `offset_seconds`, the offset of the local time of the Mac, so a plugin can say "today" or "2 days ago" in the user's time; `plugins/usage` counts the tokens of the local day this way. It is whole seconds and nothing finer, see [decisions/clock.md](decisions/clock.md).

When the plugin knows which files of that folder it reads, ask for those files and not for the folder: the grant then shows exactly what it may read, and nothing else of the folder, a `.env` neither, is within it. `plugins/manifest`, the second example of this guide, asks for three files under a fixed path where the user puts a link, `~/.config/blossom/manifest`, rather than for a folder the user chooses, which would grant the whole project:

```rust
const KINDS: [Kind; 3] = [
    Kind { path: "~/.config/blossom/manifest/package.json", read: node },
    Kind { path: "~/.config/blossom/manifest/Cargo.toml", read: rust },
    Kind { path: "~/.config/blossom/manifest/pyproject.toml", read: python },
];

fn found() -> Result<Project, &'static str> {
    for kind in &KINDS {
        match files::read_text(kind.path) {
            Ok(text) => return (kind.read)(&text).ok_or("Unreadable"),
            Err(Refusal::NotAllowed) => continue,
            Err(Refusal::NotGranted) => return Err("Not granted"),
            Err(Refusal::TooLarge) => return Err("Too large"),
            Err(Refusal::Failed) => return Err("Unreadable"),
        }
    }
    Err("No manifest")
}
```

`NotAllowed` is how the host answers a file that does not exist, so it means "try the next one". A link at a granted path or above it is followed wherever it leads, so a granted file that is itself a link is read where it leads: the grant is what the path leads to. A granted folder is stricter there, since a link inside it that leads out is refused, but it grants every file in it.

**Settings.** A plugin that the user should be able to point somewhere declares settings in its manifest, eight lines of text at most, and reads them with `blossom_plugin::settings::values()`, which needs no permission and answers every declared key with what the user typed or its default. `plugins/releases` declares one:

```rust
settings: vec![Setting {
    key: "repositories".to_owned(),
    title: "Repositories".to_owned(),
    help: Some("Up to three owner/name on GitHub, separated by spaces".to_owned()),
    default: "anthropics/claude-code openai/codex google-gemini/gemini-cli".to_owned(),
}],
```

A setting never widens what the plugin may reach: an address built from it goes through the check of the hosts like any other. Keep the host and the shape of the address in your code and put only a checked part of the value in it: releases accepts `owner/name` with an owner of letters, digits and hyphens and a name of letters, digits, `-`, `_` and `.`, never `..`, and leaves out anything else, so a value cannot become another path, a query or another host. A setting is shown in the pane and stored in plain text: never ask for a secret in one. See [decisions/settings.md](decisions/settings.md). In a test, put the values in `Access::settings`.

A plugin that asks for both capabilities can send what it reads to the hosts it asks for, and settings says so to the user. Ask for both only when the plugin cannot work otherwise, and then for the least of each: `plugins/outdated` asks for one `package.json` and one host, and sends only plain names with no scope, never the file; an unscoped name may still be private, and its README says so.

## Timers, alarms, alerts and a kept text

Version 2 of the contract adds three things for plugins that keep time, such as `plugins/focus`, a pomodoro, and `plugins/breaks`, reminders to stand up. A plugin that uses any of them says `contractVersion: 2`; one that does not stays at version 1, which every Blossom loads. An older Blossom refuses a plugin of version 2 and says which version it speaks. Why, and the threats with their tests, are in [decisions/alerts.md](decisions/alerts.md); the contract is "Version 2" of [architecture/plugins.md](architecture/plugins.md).

| Capability | The manifest asks with | The plugin calls | Limits |
|---|---|---|---|
| A timer Blossom draws | nothing | `timer` on the indicator, `{ "until": T }` or `{ "since": T }`, and the block `timers` | whole seconds since 1970, up to the year 9999 |
| An alarm and an alert | `permissions.alerts: true`, granted by the user, off by default | `alarm` during any call, then the export `wake` answers an alert or nothing | one alarm, 60 seconds to a day ahead; 12 wakes and 6 alerts an hour |
| A kept text | nothing | `remember` and `recall` | 4096 bytes |

**A timer.** Send the moment, not the time left: Blossom draws `18:42` and moves it every second while peek is in sight, without asking the plugin. The value of an indicator with a timer is what the chip says once a countdown reached zero, until the indicator is asked again. Rows whose value is a timer are a block of their own, `timers`.

**An alarm.** Set it in the call that starts something, a command or a wake, at the moment it ends; one alarm at a time, a new one replaces it. Without the grant `alarm` answers `not_granted`, and sooner than 60 seconds or later than a day `not_allowed`: say so in the indicator, and keep the timer, which needs no grant. When the time comes Blossom asks `wake` once; answer with an alert, two plain lines, and set the next alarm there. A wake may come late, after the Mac slept or Blossom was closed, so compare the kept moment with `clock::now()` rather than trusting that the time is exactly up, and catch up on every segment that ended meanwhile. The alert is drawn as a toast of the plugin, with its tile and its name, the word "Plugin", no badge and no button: never write it as if an agent said it.

**A kept text.** `remember(text)` keeps up to 4096 bytes, `recall()` reads them back in this call, later ones and after a restart. Keep JSON of your own and read it as untrusted: an older version of the plugin, a hand-edited file or a text cut short may hold anything, and the battery tries those. A text changed in a call that fails is not kept.

In Rust, with `blossom-second`, the SDK of version 2, in place of `blossom-plugin` in `Cargo.toml`:

```rust
use blossom_second::{
    Alert, CONTRACT_VERSION, Indicator, Plugin, PluginManifest, Timer, alarm, clock, storage,
};

impl Plugin for Focus {
    fn describe(&self) -> PluginManifest { … }

    fn indicator(&mut self) -> Option<Indicator> {
        let ends = self.ends();
        Some(Indicator {
            label: "Focus".to_owned(),
            value: "Over".to_owned(),
            timer: Some(Timer::Until(ends)),
        })
    }

    fn command(&mut self, _command_identifier: &str) -> Option<Panel> {
        let now = clock::now().map_or(0, |moment| moment.seconds);
        let _ = storage::remember(&format!("{{\"ends\":{}}}", now + 25 * 60));
        let _ = alarm::set(now + 25 * 60);
        None
    }

    fn wake(&mut self) -> Option<Alert> {
        Some(Alert {
            title: "Focus is over".to_owned(),
            detail: Some("Take 5 minutes.".to_owned()),
        })
    }
}

blossom_second::plugin!(Focus);
```

`blossom-second` holds what `blossom-plugin` holds and the types of version 2 in their place, and adds `alarm` and `storage`; `blossom-plugin` stays as it was, so the plugins built on it keep their bytes. `crates/infrastructure/fixtures/waking` is a complete plugin of version 2 in Rust.

In AssemblyScript:

```ts
import { Alert, Indicator, Plugin, PluginManifest, SECOND_CONTRACT_VERSION, Timer, alarm, clock, register, storage } from "@blossom/assemblyscript";

export { command, describe, indicator, panel, wake } from "@blossom/assemblyscript";

class Focus extends Plugin {
  describe(): PluginManifest {
    const manifest = new PluginManifest();
    manifest.contractVersion = SECOND_CONTRACT_VERSION;
    manifest.permissions.alerts = true;
    …
  }

  wake(): Alert | null {
    const alert = new Alert();
    alert.title = "Focus is over";
    alert.detail = "Take 5 minutes.";
    return alert;
  }
}
```

In JavaScript:

```ts
import { SECOND_CONTRACT_VERSION, alarm, clock, plugin, storage, waking } from "@blossom/javascript";

export const { describe, indicator, command, panel } = plugin({
  describe: () => ({
    contractVersion: SECOND_CONTRACT_VERSION,
    displayName: "Focus",
    contributions: { indicator: true, commands: [{ commandId: "start", title: "Start" }] },
    permissions: { alerts: true },
  }),
  indicator: () => ({ label: "Focus", value: "Over", timer: { until: ends() } }),
  command: () => {
    const now = "answered" in clock.now() ? … : 0;
    storage.remember(JSON.stringify({ ends: now + 25 * 60 }));
    alarm.set(now + 25 * 60);
    return null;
  },
});

export const wake = waking(() => ({ title: "Focus is over", detail: "Take 5 minutes." }));
```

In a test, `LoadedPlugin::allow_alerts(true)` grants Alerts, `keep(text)` starts the plugin from a kept text with no alarm, `kept()` and `alarm()` read back what it left, and `ask(Question::Wake, &access)` wakes it. The battery asks a plugin of version 2 `wake` when it asks for alerts, tries it with hostile kept texts, and checks that it held no alarm without its alerts and none outside the bounds of the host.

## Limits

A call has a time, an amount of work and a memory it may not pass, listed in "Loading" of [architecture/plugins.md](architecture/plugins.md); past any of them it is cut off and the plugin is unavailable until its next answer. A request of the network shares the time of its call. Keep each call bounded by what it reads, not by what it finds:

- `plugins/todos` stops at 1 000 folders, 20 000 entries listed, 2 000 files and 8 MiB opened, and 12 levels, and adds `+` to its count when it stopped.
- `plugins/usage` and `plugins/rollouts` read only the logs of one period, back from their end, at most 8 MiB, and read a longer period in a command of its own.
- `plugins/outdated` asks npm three names at most in one call and remembers the answers, so a project of many dependencies is compared over several looks.

Requests run one after another and share the two seconds of their call, each with the time left less a quarter of a second. Each opens its own connection, about half a second on a usual network, so three fit in a call and six do not: `plugins/news` and `plugins/outdated` send three at most. A server that hangs costs the call its time and every request after it fails at once. Bound how many requests a call sends, and say what was left unread instead of failing.

When a service limits how often it may be asked, count the looks, or keep the time of the last request with `clock::now`: peek asks an indicator about once a minute, sooner only after a command, a grant or a revocation, or a failure, so `plugins/releases` reads GitHub again only after 30 looks, and stops at the first answer that says it is limited, with no retry. When the service says in a header how many requests are left, ask for it with `network::get_answering(url, headers, &["x-ratelimit-remaining", "x-ratelimit-reset"])`: the answer carries in `headers` those of the names the server sent, plain, and nothing else. `plugins/releases` sends nothing more while GitHub said none is left and `clock::now` is before the reset.

Measure on the worst input you can build, and keep a wide margin: a test build of the host is several times slower than the app.

## Testing it through the host

A plugin is tested as Blossom runs it: built optimized for WebAssembly, loaded by the real host, asked with a scope the test grants. `blossom-harness` does that. From `plugins/status/tests/status.rs`, with its helper written inline:

```rust
use std::sync::Arc;

use blossom_harness::{
    Access, Answer, Indicator, LoadedPlugin, NetworkResponse, Question, Recorded, TemporaryFolder,
};

#[test]
fn without_the_network_it_reaches_nothing_and_says_what_it_needs() {
    let home = TemporaryFolder::new("status");
    let page = NetworkResponse {
        status: 200,
        body: include_str!("../fixtures/github.json").to_owned(),
    };
    let network = Arc::new(Recorded::new([(
        "https://www.githubstatus.com/api/v2/status.json".to_owned(),
        page,
    )]));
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
- `Recorded` answers the network with responses recorded once, by address, after the host checked the address against the grant and the size, and keeps of the `headers` of a recorded response only those the request named, as it does with a real one; it never reaches the network. `Recorded::new(…).waiting(duration)` answers each request only after that wait, and fails a request with less time left than the wait once that time is spent, as a slow server does: a request gets the time its call has left, less a quarter of a second. Record a real answer once with `curl` and keep it in the `fixtures` folder of the plugin.
- `Access` is the scope the test grants: `Access::default()` grants nothing, and `folders` maps a name to the folder the test chose, `~/…` under its home folder.
- `ask` answers with the types the core reads, not those of the SDK: a block is `Block::Rows(rows)`, `Block::Chips(labels)`, `Block::Code(text)`, `Block::Buttons(buttons)`, `Block::Meters(meters)` or `Block::Links(links)`, a state is a `StageStatus` with `Working` for `InProgress`, a progress a `Progress` and the address of a link a `WebAddress`, read with `text()`; and a command is `Question::Command(CommandIdentifier(…))`.
- `network.asked()` lists, in order, every address the plugin asked for that passed the checks of the host: assert on it to show what a plugin sends, and that it sends nothing without its grant.
- Each `LoadedPlugin::start` compiles the module in a test build of the host, a few seconds each, and starts run one at a time; a test that loads ten homes takes a minute.
- Write a hostile character as an escape, `"\u{202e}"` in Rust or `\u202e` inside JSON: the compiler refuses a literal that holds a character that reorders text as it is, and an escape reads better for the rest.
- The clock of the harness stands still, at 0 seconds and offset 0, until the test sets it with `set_time(Moment { seconds, offset_seconds })`; `plugins/usage` tests a day that starts at a local midnight that way.

Test at least: the manifest asks for exactly what it should; without a grant it reaches nothing and says so; with it, it answers right on fixtures; and hostile input, a file too large, binary, a link out of the folder, broken JSON, an answer too large, a server that hangs, text that reorders or hides itself, leaves it answering and inside its scope.

### The rules every plugin keeps

One test of every plugin runs the battery of the harness, which checks the rules that hold for any plugin, with files and answers it builds itself:

```rust
#[test]
fn it_keeps_the_rules_every_plugin_keeps() {
    blossom_harness::conforms("blossom-status");
}
```

It fails with the list of what the plugin broke: a description of the package that is not one plain line, a path that reaches a place of credentials such as `~/.ssh`, an indicator that says nothing without a grant, an answer the host refuses or that runs out of time with any of its hostile files, folders, servers, headers, moments and settings, answers that differ when nothing changed, a request to a host the manifest does not list or a post to one it does not name in `sends`, answers or requests that change with a hidden file or a file outside the manifest, requests that change with what the plugin read towards a host it does not name in `sends`, and, for a plugin with a token, answers or requests that change with the token, or a token that shows or travels anywhere but in the header Blossom adds. It chooses the folders the plugin asks for and fills its settings itself. The rules, the scenarios and what the battery cannot see are in [decisions/conformance.md](decisions/conformance.md).

A plugin that sends something it read from a file to a host names that host in `sends` of its manifest, as `plugins/outdated` does with the names of dependencies it sends to npm. One that reads a hidden path inside a folder it was granted or the user chose declares it in its `Cargo.toml`, relative to the folder, and says it in its README:

```toml
[package.metadata.blossom]
hidden = [".git", ".git/HEAD"]
```

`plugins/branch` reads `.git/HEAD` in the repository the user chose; every other plugin declares nothing. The battery does not replace the tests of what a plugin shows: it knows nothing of what is right for it.

`bun run test` runs the tests of every plugin.

## Writing it down

In the same change: `bun run index`, which writes the entry of the plugin in `plugins/index.json` and its row in `plugins/README.md` from what the plugin tells the host, and which the lint checks; the `README.md` in the folder of the plugin, every section of the template filled, that says what it shows, what it asks for, exactly what it reads and what it sends; its name in the Plugins row of "What exists" of [architecture/plugins.md](architecture/plugins.md); and its line in [roadmap/plugins.md](roadmap/plugins.md). A choice the plugin makes, such as which hosts or how often, is a row under Plugins among the decisions of [roadmap/README.md](roadmap/README.md), with what was discarded and how to revert it; and its row in the table at the end of this guide. See "Keeping it true" in [README.md](README.md).

## Contributing a plugin

A plugin joins this repository through a pull request that adds its folder under `plugins/`, best started with `bun run plugin`, its entry in the index and its row in the tables named under "Writing it down". Continuous integration builds it, lints it and runs its tests and the battery; what follows is what the project accepts and what a person still reads.

This pull request is also the only way into the catalog that Blossom adds plugins from. There are no accounts and no upload of a module: what users download is always built from the code merged in `main`.

1. **Whoever contributes** opens the pull request with the source, the README with every section, the tests and the battery, and the description below. A change to the folder of a plugin already published, its `README.md` aside, raises `version` in its `Cargo.toml`, or in its `package.json` for a plugin in AssemblyScript or JavaScript; a crate that inherits the version of the workspace writes its own there. A change to an SDK or to the core raises no version: what is published stays as it was.
2. **Continuous integration** builds, lints and tests it with the battery, and its job `catalog` compares it with the catalog published: a plugin published before whose folder changed since the commit of that publication without a new version fails there, with the files that changed.
3. **The maintainer** reviews it with the list below, and merges it.
4. **Merging is publishing.** The workflow of the catalog builds the new version from `main`, keeps every version already published as it was, signs the index and deploys it to the catalog, with no other step; users see it the next time they browse. See [roadmap/catalog.md](roadmap/catalog.md).

### What the project accepts

- **It describes, Blossom draws.** Rows with their state, chips, a code block, buttons, meters and links; no attempt to draw through text, such as art made of characters or a line padded to look like a layout, a bar of block characters, or a label that writes a key to press.
- **Never in the ear.** The ear belongs to agents, and a plugin has no way into it; nor does it imitate an agent, a session or a request elsewhere, in its name, its words or its logo.
- **It never acts by itself.** It does its work when the host asks, and a command does what its title says, nothing more. One that asks for alerts wakes only at the time its work needs, and its alerts are plain words of its own: never an imitation of an agent, a request or Blossom.
- **It asks for the least.** The fewest hosts and paths, files rather than a folder when it knows which files it reads, one capability when one is enough. Both capabilities only when the plugin cannot work otherwise, with every host it sends to declared under `sends`.
- **It says what it misses.** Without a grant, or when what it reads is missing, broken or too large, it answers with words of its own that say why.
- **No credential, no tracking.** It asks for no place that holds credentials, reads no token, and sends nothing to measure its users; what it sends is only what its work needs, and its README says all of it.
- **Marks used as their holders allow.** A name, a logo or a word of a product is used only to name that product, and only as its holder's terms allow. A plugin about a product whose holder asks for permission first uses its name in words and no logo. [trademarks.md](trademarks.md) records the terms of the logos Blossom ships and the choices still open about some of them; a plugin follows the stricter reading. A plugin does not take the name of Blossom, of an agent, or of another plugin.
- **One purpose, in English,** with a README that keeps every section of the template.

### What a person checks

The battery checks the rules a machine can see, listed in [decisions/conformance.md](decisions/conformance.md). A review reads, for every plugin:

1. **The manifest against the README.** Every host and path the manifest asks for is in the README with why; nothing in the README is missing from the manifest; a path is the narrowest that works.
2. **What it sends.** Every address it builds, read in the code: which part of a file or of an answer goes into it, and whether `sends` and the README say so. The battery does not see a request sent only for one word, nor names, sizes and times of files.
3. **Hosts and paths built at run time.** A host or a path put together from pieces, or read from an answer, which the battery does not see; the host refuses it in Blossom when the manifest does not list it, and it has no place in a plugin of the repository. An address made of a host written in the module and a part read from a file is fine, and is what check 2 reads.
4. **What it shows.** That text read from a file or a server is shown only through `text::line` or in words of its own, never cut into something believable but wrong, and that every word it shows is true for every refusal.
5. **Its limits.** The bound of each call in the README matches the constants in the code, and the worst input in its tests is the worst the plugin can meet.
6. **Its tests.** They cover its own behavior on fixtures read once from the real service, with the date and how they were read, and the hostile input particular to it, beyond the battery.
7. **Its name, description and logo.** True, plain, and within [trademarks.md](trademarks.md) and the rules above.
8. **What only a person can try.** The steps of "Trying it by hand" in its README, followed once on a Mac, with what was seen written in the pull request.
9. **Its dependencies.** Each crate beyond the SDK, `serde` and `serde_json`, or each package of npm, justified in the commit that adds it; nothing that reaches the network, a clock or the file system on its own. A package of npm is bundled into the file the catalog publishes, so it is read like the code of the plugin.

### The description of the pull request

```markdown
## What it is

<One or two sentences: what it shows, for whom.>

## What it asks for

- Network: <hosts, or none>, because <why>.
- Files: <paths, or none>, because <why>.
- Sends what it read: <hosts and what, or nothing>.
- Hidden paths it reads: <paths, or none>.

## How it was checked

- `cargo test --package blossom-<name>`, the battery included.
- Fixtures read from <where>, on <date>, with <how>.
- By hand: <the steps of its README that were followed, and what was seen>, or not tried by hand.

## What is left open

<Anything a reviewer should know: a limit, a format not verified against the real service, a question.>
```

## Installing it

```sh
cargo build --package blossom-status --target wasm32-unknown-unknown --release
```

In Blossom, open settings with `⌘,`, choose Plugins, then "Add plugin", and pick `target/wasm32-unknown-unknown/release/blossom_status.wasm`. Blossom checks the module, copies it into its folder of plugins as `blossom-status` and turns it on. Turn on its network next to the hosts it lists. Rest the pointer on the ear to open peek and see its chip, and find "Refresh" and "Open its panel" in the command bar. A grant takes effect on the next call and makes the chip stale, so peek asks again the next time it opens.

A plugin in JavaScript is added the same way, from its `build/<name>.js`; see [Writing it in JavaScript](#writing-it-in-javascript). A module that cannot be added stays under the list with why, one of the failures of "Loading" in [architecture/plugins.md](architecture/plugins.md); [troubleshooting.md](troubleshooting.md) covers the most common ones.

## Writing it in TypeScript

A plugin can be written in [AssemblyScript](https://www.assemblyscript.org), a language with the syntax of TypeScript that compiles straight to WebAssembly, with `sdks/assemblyscript`. It is not TypeScript as Node or a browser runs it: there is no interpreter inside the module, which is what lets it pass the inspection of the host as it is. For the language itself, see [Writing it in JavaScript](#writing-it-in-javascript). Everything above holds, the contract, the permissions, the limits, the battery and the review; this section says only what changes.

**What the language leaves out**, from [its status](https://www.assemblyscript.org/status.html): there is no `any`; a union type is only a class or `null`; a function cannot capture a variable around it; `throw` stops the call; there are no regular expressions; numbers are typed, `i32`, `u64`, `f64`; and a package of npm written for JavaScript does not compile. `Math.random`, `Date.now`, `trace` and `console` need imports the host does not give, so the build refuses a plugin that uses them; the time comes from `clock.now()`.

### Starting it

```sh
bun run plugin tides assemblyscript
bun install
cd plugins/tides && bun run build && cd ../..
bun run index
cd plugins/tides && bun run test
```

`bun run plugin <name> assemblyscript` copies `sdks/assemblyscript/template` into `plugins/<name>`, with the same rules for the name as the crate, and adds the folder to `exclude` of the workspace in `Cargo.toml`, since it is not a crate. The index reads the built module, so build it before `bun run index`. The folder holds three files:

| File | Holds |
|---|---|
| `package.json` | The package `@blossom/<name>`, its `description`, which the battery checks as it checks the one of a crate, and `blossom`: `module`, the file the build writes, and `hidden`, the hidden paths it reads, as `[package.metadata.blossom]` does for a crate. Its scripts: `build`, `test`, which builds and runs the battery, and `lint`, which checks its entry in the index. |
| `turbo.json` | That `build/` is what its build makes, so a build taken from the cache of Turborepo still leaves the module. |
| `assembly/index.ts` | The plugin. |

`blossom-assemblyscript`, the build of the SDK, compiles `assembly/index.ts` with the incremental garbage collector, moves the start function AssemblyScript writes for the values at the top of a file into the first call of each export, which the host runs within the limits of that call, and refuses any import the host does not give.

### The plugin

```ts
import { Block, Button, Command, Indicator, NetworkPermission, Panel, Plugin, PluginManifest, Row, register } from "@blossom/assemblyscript";

export { command, describe, indicator, panel } from "@blossom/assemblyscript";

class Status extends Plugin {
  describe(): PluginManifest {
    const network = new NetworkPermission();
    network.hosts = ["www.githubstatus.com", "status.claude.com", "status.openai.com"];
    const manifest = new PluginManifest();
    manifest.displayName = "Status";
    manifest.contributions.indicator = true;
    manifest.permissions.network = network;
    return manifest;
  }

  indicator(): Indicator | null { … }
  command(commandIdentifier: string): Panel | null { … }
  panel(): Panel | null { … }
}

register(new Status());
```

A plugin extends `Plugin`, registers one value with `register`, and exports the four functions of the SDK by name; only `describe` is required, as in Rust. `contractVersion` starts at the version of the contract. The value lives as long as the module, the same as in Rust. `sdks/assemblyscript/examples/status` and `sdks/assemblyscript/examples/manifest` are the two plugins of this guide, written again; read them next to their Rust.

The types are generated from the JSON Schema of the contract by `bun run generate`, so they cannot fall behind it. They are classes with a default for every field, written field by field; a field the schema allows to be missing is `null` or empty, and is left out of the JSON as the Rust types leave it. A kind of block is a static function: `Block.rows(rows)`, `Block.chips(chips)`, `Block.code(text)`, `Block.buttons(buttons)`, `Block.meters(meters)` and `Block.links(links)`; a logo is `Logo.catalog(name)` or `Logo.path(path)`. Each limit of a text or a list is a static field, such as `Indicator.maximumValueLength`. An enumeration of the contract is a set of string constants: a token is declared with a `CredentialPermission` whose `kind` is one of `CredentialKind.bearer`, `CredentialKind.token`, `CredentialKind.authorization` and `CredentialKind.apiKey`, and the state of a row is one of `StageStatus.pending`, `StageStatus.inProgress`, `StageStatus.completed`, `StageStatus.failed` and `StageStatus.skipped`, or `null`. These came out of `bun run generate` when the contract gained them, with no change to the SDK but naming them among its exports.

| In Rust | In AssemblyScript |
|---|---|
| `network::get(url, headers)` | `network.get(url, headers)`, `headers` a `Map<string, string>` |
| `network::get_answering(url, headers, names)` | `network.getAnswering(url, headers, names)` |
| `network::post(url, headers, content_type, body)` | `network.post(url, headers, contentType, body)` |
| `files::read_text(path)`, `files::read_window(path, from)` | `files.readText(path)`, `files.readWindow(path, from)` |
| `files::entries(path)` | `files.entries(path)` |
| `clock::now()`, `settings::values()` | `clock.now()`, `settings.values()` |
| `text::line(text, length)` | `text.line(text, length)` |
| `serde_json` | `parse(text)`, a `JsonValue` with its `kind`, `field(name)`, `string()`, `items` and the numbers of `natural()` and `whole()` |

Each function of the host answers a `Reply`: its `answer`, or `null` and its `refusal`, one of the strings of `Refusal`: `Refusal.notGranted`, `Refusal.notAllowed`, `Refusal.tooLarge` and `Refusal.failed`.

```ts
const reply = network.get(service.address(), headers);
const response = reply.answer;
if (response === null) {
  return reply.refusal == Refusal.notGranted ? Health.NotChecked : Health.Unreachable;
}
```

`parse` reads JSON as `serde_json` does, nesting 127 deep at most; `natural()` and `whole()` are for a value `isNatural()` or `isWhole()` says fits in 64 bits, which a fraction, an exponent or a number past the bounds does not. It has two differences a plugin may meet: a key written twice in one object reads as its last value, where a struct of serde refuses it, and an object is read only from `{…}`, where serde also reads a struct from an array of its fields. Text is UTF-16 inside AssemblyScript and UTF-8 on the way to the host; the SDK writes a lone surrogate as U+FFFD.

### Testing it

`bun run test` builds the module and runs the battery every plugin passes on it through the real host, `cargo run --quiet --package blossom-harness --bin conform -- @blossom/<name>`. The harness loads a Bun package whose `package.json` names `blossom.module` from that file, already built, so a test in Rust can load it the same way, `LoadedPlugin::start("@blossom/<name>", home, network)`, with everything in [Testing it through the host](#testing-it-through-the-host). The tests of what a plugin shows are written that way, in Rust; `sdks/parity` is the example. The catalog publishes it as it publishes a crate, built and tested by the `build` and `test` scripts of its `package.json`; it starts at `version` 0.1.0 there.

### What it costs

Measured on the two examples and their Rust, built as they ship, on one laptop with a load average of 40 to 50, through a release build of the real host; each module is described once and asked for its indicator, without a grant, thirty-one times. Fuel was counted by a stand-in for the kernel of Extism that counts the instructions of the plugin alone.

| | `status`, AssemblyScript | `status`, Rust | `manifest`, AssemblyScript | `manifest`, Rust |
|---|---|---|---|---|
| Module | 42 228 bytes | 305 244 bytes | 38 255 bytes | 283 698 bytes |
| Described: inspected, compiled and asked, in two runs | 51 and 59 ms | 646 and 781 ms | 40 and 51 ms | 688 and 711 ms |
| An indicator, median | 68 and 74 µs | 24 and 43 µs | 35 and 42 µs | 33 and 34 µs |
| Fuel of `describe` | 135 221 | 59 289 | 123 073 | 58 840 |
| A `package.json` of 1 MiB, mostly line feeds: fuel and pages of memory | | | 468 million, 100 | 194 million, 100 |

Reading a file of 1 MiB of plain text and nothing else, `sdks/assemblyscript/fixtures/memory` against `crates/infrastructure/fixtures/probe`, costs 26 million units of fuel and reaches 108 pages of memory in AssemblyScript, against 12 million and 52 pages in Rust.

The code of AssemblyScript is smaller and compiles faster, so a module loads sooner; a call does more work for the same answer, most of it on large text, which AssemblyScript holds as UTF-16 and builds through a garbage collector. Keep the bounds of Limits, and measure on the worst input: a call of a plugin in AssemblyScript reaches the two seconds sooner.

## Writing it in JavaScript

A plugin can be written in JavaScript, or in TypeScript compiled to it, with `sdks/javascript`: the language as it is, with `any`, classes, closures, `JSON`, regular expressions, `Map`, `Promise` and the pure packages of npm a bundle can hold. A plugin in JavaScript is not a module of WebAssembly: it is one file, `<name>.js`, which Blossom runs in the engine of JavaScript it brings, QuickJS-NG inside the same runtime and with the same limits as a module; the decision is in [decisions/javascript.md](decisions/javascript.md). Everything above holds, the contract, the permissions, the limits, the battery and the review; this section says only what changes.

**What a plugin has, and what it does not.** The language of ECMAScript 2024 and later as QuickJS-NG implements it, and one global of Blossom, `blossom`, which the SDK wraps. There is no `fetch` of the browser, no `XMLHttpRequest` or `WebSocket`, no `setTimeout`, `setInterval` or other timer, no `console`, no `require`, `process` or module of Node, no `performance` and no `WeakRef`. `eval`, `Function` and the constructors of functions throw: the code of a plugin is its file, never text it reads or downloads. `Date` tells the moment the call started, the one `clock.now()` tells, in whole seconds, and does not move within a call; `Math.random` gives the same numbers in every instance. The stack of JavaScript is small: recursion stops at about 90 calls, and `JSON.parse` and `JSON.stringify` throw a `RangeError` past about a thousand levels, which a plugin can catch.

**Packages of npm.** A package that only computes, such as a parser, a formatter of dates or a library of validation, is bundled into the file by the build. One that needs Node, the DOM, a timer or the network of the browser does not work: the build refuses a module of Node it cannot replace, and a global that is missing throws when it is used. The bundle is 4 MiB at most.

**Whole numbers.** The contract carries whole numbers of 64 bits and JavaScript holds them exactly up to 2^53 − 1, `Number.MAX_SAFE_INTEGER`. The SDK refuses to send a number in an answer that is not a whole number from 0 to 2^53 − 1, and the call fails with that reason; BigInt is not sent either. A number a host function answers, such as the size of a file, is a number of JavaScript, exact below 2^53.

### Starting it

```sh
bun run plugin tides javascript
bun install
cd plugins/tides && bun run build && cd ../..
bun run index
cd plugins/tides && bun run test
```

`bun run plugin <name> javascript` copies `sdks/javascript/template` into `plugins/<name>`, with the same rules for the name as the crate, and adds the folder to `exclude` of the workspace in `Cargo.toml`. The folder holds:

| File | Holds |
|---|---|
| `package.json` | The package `@blossom/<name>`, its `description`, which the battery checks, and `blossom`: `module`, the file the build writes, and `hidden`, the hidden paths it reads. Its scripts: `build`, `test`, which builds and runs the battery, and `lint`, which checks its types and its entry in the index. Packages of npm the plugin uses go in its `dependencies`. |
| `turbo.json` | That `build/` is what its build makes. |
| `tsconfig.json` | The settings of TypeScript of the repository, through the SDK. |
| `source/index.ts` | The plugin; `source/index.js` for one in plain JavaScript. |

`blossom-javascript`, the build of the SDK, bundles `source/index.ts` and everything it imports with Bun into one ES module for a browser, `build/<name>.js`, and refuses one past 4 MiB or with a control character Blossom would refuse.

### The plugin

```ts
import { CONTRACT_VERSION, network, plugin, type PluginManifest } from "@blossom/javascript";

const HOSTS = ["www.githubstatus.com", "status.claude.com", "status.openai.com"];

function manifest(): PluginManifest {
  return {
    contractVersion: CONTRACT_VERSION,
    displayName: "Status",
    contributions: { indicator: true, panel: true },
    permissions: { network: { hosts: HOSTS } },
  };
}

export const { describe, indicator, command, panel } = plugin({
  describe: manifest,
  indicator: () => ({ label: "Status", value: summary() }),
  panel: () => ({ title: "Status", blocks: [{ block: "rows", rows: rows() }] }),
});
```

`plugin` takes the four functions, of which only `describe` is required, and gives back the four exports, which the file exports by name: each writes the answer as JSON and reads the command it is asked for. What the module keeps at its top level lives as long as the instance, the same as the value of a plugin in Rust, and starts again from nothing after a failure. `sdks/javascript/examples/status` and `sdks/javascript/examples/manifest` are the two plugins of this guide, written again; read them next to their Rust.

The types are generated from the JSON Schema of the contract by `bun run generate`, so they cannot fall behind it: the answers are plain objects, a kind of block is `{ block: "rows", rows }`, a logo `{ catalog: name }` or `{ path: data }`, and a field the schema allows to be missing is optional. Each limit of a text or a list is in an object of its type, such as `IndicatorLimits.maximumValueLength`, and an enumeration is an object of string constants and a type of the same name: `StageStatus.completed`, `CredentialKind.bearer`, `Refusal.notGranted`.

| In Rust | In JavaScript |
|---|---|
| `network::get(url, headers)` | `network.get(url, headers)`, `headers` an object of strings |
| `network::get_answering(url, headers, names)` | `network.getAnswering(url, headers, names)` |
| `network::post(url, headers, content_type, body)` | `network.post(url, headers, contentType, body)` |
| `files::read_text(path)`, `files::read_window(path, from)` | `files.readText(path)`, `files.readWindow(path, from)` |
| `files::entries(path)` | `files.entries(path)` |
| `clock::now()`, `settings::values()` | `clock.now()`, `settings.values()` |
| `text::line(text, length)` | `text.line(text, length)` |
| `serde_json` | `JSON.parse`, or `parse(text)`, which answers `undefined` instead of throwing |

Each function of the host answers `{ answered: … }` or `{ refused: … }`, the JSON of the host as it is:

```ts
const reply = network.get(service.address(), { accept: "application/json" });
if ("refused" in reply) {
  return reply.refused === Refusal.notGranted ? Health.notChecked : Health.unreachable;
}
```

`JSON.parse` is not `serde_json`. The examples read what the Rust plugins read, and where `serde_json` refuses a document they refuse it too: a field the plugin reads that holds a lone surrogate, a key of an object it reads that holds one, and a struct written as an array of its fields, which serde reads and the examples read the same way. Two differences are left: a key written twice reads as its last value, where serde refuses it; and a document nested past what the stack of the engine holds, about a thousand levels, is refused by `JSON.parse` even where serde skips the part it does not read.

### Testing it

`bun run test` builds the file and runs the battery every plugin passes on it through the real host, `cargo run --quiet --package blossom-harness --bin conform -- @blossom/<name>`. The harness loads a Bun package whose `blossom.module` names a `.js` file as a plugin in JavaScript, so a test in Rust can load it as any other, `LoadedPlugin::start("@blossom/<name>", home, network)`; `sdks/parity` is the example. `sdks/javascript/fixtures` holds the plugins the battery must fail: one that sends what it reads, one that recurses without end, one that keeps memory without end, one that throws from every export, one that rewrites `Object.prototype` under its answers, one that answers with more than 64 KiB, and one that reaches for `fetch` and the other globals a plugin does not have.

### What it costs

Measured on the two examples in the three languages, built as they ship, through a release build of the real host on one laptop with a load average of 3 to 12; each plugin is described, asked for its indicator once by its thread, then thirty times more without a grant, twice. The indicator of `status` without the network computes its answer only; that of `manifest` asks the host for three files.

| | `status`, Rust | `status`, AssemblyScript | `status`, JavaScript | `manifest`, Rust | `manifest`, AssemblyScript | `manifest`, JavaScript |
|---|---|---|---|---|---|---|
| File | 315 449 bytes | 46 689 bytes | 6 870 bytes | 302 209 bytes | 40 590 bytes | 7 383 bytes |
| Described | 189 and 191 ms | 40 ms | 1.1 to 1.4 ms | 182 and 183 ms | 36 and 37 ms | 1.1 and 1.3 ms |
| First answer of its thread | 188 and 189 ms | 39 ms | 0.8 to 1.0 ms | 181 and 182 ms | 36 ms | 0.9 ms |
| An indicator, median | 17 µs | 44 µs | 64 to 78 µs | 15 µs | 22 and 25 µs | 39 and 40 µs |

Blossom compiles the engine once, the first time it describes a plugin in JavaScript: 573 ms in this run, against 4.9 s on a laptop under heavy load in [roadmap/typescript.md](roadmap/typescript.md); after that a plugin starts in about a millisecond, since only its file is read. An instance of the engine holds 21 pages of memory, 1.3 MiB, once started, and 22 once either example answered, of the 256 it may hold. An indicator of `status` costs about 300 000 units of fuel, of the 2 000 000 000 a call has.

**Choosing.** Rust gives the fastest calls and the strictest types, and the largest module. AssemblyScript gives a small module that loads quickly and the syntax of TypeScript, without its JavaScript. JavaScript gives the whole language and its packages, the smallest file and the quickest start once the engine is compiled, and the slowest calls: several times Rust on small answers, more on large text, so keep the bounds of Limits and measure on the worst input. All three answer to the same contract, the same permissions and the same battery, and the catalog publishes all three: a plugin in JavaScript as `modules/<name>/<version>.js`, built and tested by the scripts of its `package.json`.

## The plugins

| Plugin | Asks for | Shows |
|---|---|---|
| [`plugins/status`](../plugins/status/README.md) | The network, three status pages | Whether GitHub, Claude and OpenAI work, with a state and a link to each page |
| [`plugins/branch`](../plugins/branch/README.md) | Files, one repository the user chooses | Its branch, from `.git/HEAD` |
| [`plugins/todos`](../plugins/todos/README.md) | Files, one folder the user chooses | Its `TODO` and `FIXME` marks |
| [`plugins/usage`](../plugins/usage/README.md) | Files, the logs of Claude Code, and one folder of them the user may choose | The tokens of today, the last 7 days and this month, by project, model and day, and their cost at the dated list prices of Anthropic |
| [`plugins/rollouts`](../plugins/rollouts/README.md) | Files, the logs of Codex, and one folder of them the user may choose | The same for Codex at the list prices of OpenAI, and the limits of the plan as Codex last read them |
| [`plugins/manifest`](../plugins/manifest/README.md) | Files, three manifests of one linked project | Its kind, name and version |
| [`plugins/releases`](../plugins/releases/README.md) | The network, the API and the pages of GitHub | The latest release of up to three repositories of its setting, Claude Code, Codex and Gemini CLI by default, with a link to each |
| [`plugins/news`](../plugins/news/README.md) | The network, the API of Hacker News | The headlines of its front page, made plain |
| [`plugins/outdated`](../plugins/outdated/README.md) | Files, one `package.json`, and the network, the registry of npm | Its dependencies a major version behind |
| [`plugins/linear`](../plugins/linear/README.md) | The network, sending to the API of Linear with a token it never sees | The open issues assigned to you |
| [`plugins/reviews`](../plugins/reviews/README.md) | The network, sending one query to the GraphQL API of GitHub with a token it never sees, and links to the pages of GitHub, version 2 | The pull requests waiting for your review, and yours with their checks and their review |
| [`plugins/coins`](../plugins/coins/README.md) | The network, the public API of CoinGecko | The price and the change over 24 hours of the coins of its setting; written in JavaScript |
| [`plugins/breaks`](../plugins/breaks/README.md) | Alerts, version 2 | When the next break comes, counted down by Blossom, and an alert to stand up or rest the eyes every 50 minutes within the hours of its setting; written in JavaScript |
| [`plugins/focus`](../plugins/focus/README.md) | Alerts, version 2 | A pomodoro: the segment and the time left, counted down by Blossom, an alert when a focus or a break ends, and the pomodoros of today; written in JavaScript |
| [`plugins/clocks`](../plugins/clocks/README.md) | The network, the geocoding and forecast APIs of Open-Meteo, and its site for the links of its attribution | The time in up to six cities of its setting, with summer time counted, and how far each is from the Mac; written in JavaScript |
| [`plugins/countdown`](../plugins/countdown/README.md) | Nothing | How long until a date of its setting, in days, then hours and minutes on the last day, or how long since it passed; written in JavaScript |
| [`plugins/vercel`](../plugins/vercel/README.md) | The network, reading the API of Vercel with a token it never sees, and links to its pages, version 2 | Your latest deployments, with their state, age and a link to each |
| [`plugins/weather`](../plugins/weather/README.md) | The network, the forecast and geocoding APIs of Open-Meteo, and its page for the link of its attribution | The weather now, today and the next three days in the city of its setting; written in JavaScript |
