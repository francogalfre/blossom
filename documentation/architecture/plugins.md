# Plugins

A plugin is a WASM module that runs inside Blossom. Plugins are meant for small additions: an indicator, a command, a panel. Anything that drives an agent is an adapter, not a plugin; see [protocol.md](protocol.md).

The contract exists and a sample plugin loads through the host. No plugin is loaded by the running app yet.

## What exists

| Piece | Where | State |
|---|---|---|
| Contract | `crates/protocol/src/plugin` | the manifest, the indicator, the command and the panel with its blocks, version `1` |
| JSON Schema | `crates/protocol/generated/plugin.json` | written by `bun run generate` |
| SDK | `sdks/plugin` | a trait with one method per export and a macro that exports them |
| Sample | `plugins/tally` | a count: an indicator, two commands and a panel |
| Port | `PluginHost` in `crates/application/src/ports` | declared |
| Host | `ExtismPluginHost` in `crates/infrastructure/src/plugin` | loads a module, reads its manifest and checks it |

The host is not wired into the composition root. Nothing calls it, and it calls no export but `describe`.

## Contract

A plugin is a `cdylib` built for `wasm32-unknown-unknown`. It exports up to four functions with fixed names. Each takes and returns JSON with `camelCase` keys; a discriminator value is `snake_case`. The decision is in [../decisions/contract.md](../decisions/contract.md).

| Export | Takes | Returns | The host calls it |
|---|---|---|---|
| `describe` | nothing | the manifest | right after loading the module |
| `indicator` | nothing | an indicator, or `null` | only if the manifest declares an indicator |
| `command` | `{ "commandId": "add" }` | `{}`, or `{ "panel": … }` | only for a command the manifest declares |
| `panel` | nothing | a panel | only if the manifest declares a panel |

A plugin never does anything by itself: it has no way to call the host, and the host decides when to ask. A plugin ignores the keys it does not know in what it is given, and anything given to `describe`, `indicator` and `panel`, so that the host can pass more later.

A manifest carries no identifier. The host names a plugin after its file, so a plugin cannot choose who it is.

### The manifest

```json
{
  "contractVersion": 1,
  "displayName": "Tally",
  "logo": { "path": "M4 4h2v16H4zM9 4h2v16H9zM14 4h2v16h-2zM19 4h2v16h-2z" },
  "contributions": {
    "indicator": true,
    "commands": [
      { "commandId": "add", "title": "Add one" },
      { "commandId": "reset", "title": "Start again" }
    ],
    "panel": true
  }
}
```

- `contractVersion` is required. It is a single integer that only changes on a breaking change, like the version of the adapter protocol. The current version is `1`. The host reads it before anything else in the manifest, so a plugin that speaks another version is not loaded and the reason says which version it speaks, whatever fields the rest of the JSON has.
- `displayName` is required. It is whatever the plugin says: nothing stops a plugin from taking the name of an agent or of Blossom. A surface that names a plugin always shows that it is a plugin.
- `logo` is optional. It is the same field as in the manifest of an agent, with the same two forms and the same check; [protocol.md](protocol.md) describes them under `initialize`. A logo the host cannot use is dropped and the plugin is still loaded. A tile needs two colors, and the manifest of a plugin has none yet; that is a question in [../roadmap/README.md](../roadmap/README.md).
- `contributions` is optional, and so is each of its members. What the manifest does not declare, the host never asks for. A `commandId` is lowercase letters, digits, dots, underscores and hyphens, starting with a letter or a digit, 64 characters at most: `add`, `reset-all`. It only has to mean something to the plugin, and no two commands share one.

### The indicator

```json
{ "label": "Tally", "value": "3" }
```

A label and a value, drawn as one neutral chip. `null` means the plugin has nothing to say and shows no chip. An indicator carries no color and no state.

### A command

The host passes the identifier of the command the user picked. The plugin runs it and answers with nothing to show, `{}`, or with a panel, `{ "panel": … }`.

### The panel

```json
{
  "title": "Tally",
  "subtitle": "Counted since Blossom started",
  "blocks": [
    { "block": "rows", "rows": [{ "title": "Count", "subtitle": "Since the last reset", "value": "3" }] },
    { "block": "chips", "chips": [{ "label": "Kept in memory" }] },
    { "block": "code", "text": "|||" },
    { "block": "buttons", "buttons": [{ "label": "Add one", "commandId": "add" }] }
  ]
}
```

A panel is a header and blocks. The header is the `title` and the optional `subtitle`; Blossom adds the tile of the plugin. The blocks are the parts Blossom already draws, in the order the plugin gives them, and only these four:

| Block | Holds |
|---|---|
| `rows` | Rows: a `title`, an optional second line `subtitle` and an optional trailing `value`. |
| `chips` | Neutral chips, each with a `label`. |
| `code` | One `text`, drawn as a code block. |
| `buttons` | Buttons: a `label` and the `commandId` of the command of this plugin that the button runs. |

A plugin describes and Blossom draws: there is no markup, no image, no color, no font and no size to send. A block of a kind Blossom does not have makes the whole answer unreadable, so a plugin that uses a block newer than the Blossom that runs it has no panel there. A key Blossom does not know, such as a color on a row, is ignored. A button can only run a command of its own plugin: it cannot open a link or run anything else.

### Limits

Every text a plugin sends is plain: one line with something to read in it. The host reads the Unicode general category of each character. The text holds no control or format character, no private use, surrogate or unassigned code point, no separator of lines or paragraphs, and none of the few letters and symbols that are drawn as nothing, such as fillers and variation selectors; so no character reorders a line, breaks it, or hides something: zero-width spaces, soft hyphens and tag characters are refused. A joiner is only kept after a visible character, two in a row at most, as emoji and some scripts need, and no more than four combining marks of any script stack on one character. The text of a code block is the exception to one line: it may hold line feeds and tabs.

The limits are constants in `crates/protocol/src/plugin/limits.rs`. The schema carries the lengths, the counts and the pattern of a command identifier; the rule about plain text is only in the host. To check a manifest against the schema, use the definition `PluginManifest` under `$defs`, and the other definitions for the other answers: the root of the document only lists the exports.

| What | At most |
|---|---|
| A name, a title, a subtitle, a label, a value | 128 characters |
| A command identifier | 64 characters |
| The label and the value of an indicator | 32 characters each |
| The text of a code block | 8192 characters |
| Commands, blocks, and the rows, chips or buttons of one block | 32 |

The host checks the manifest against them today. A manifest that breaks one is refused whole, with the reason, and nothing is cut to fit. The host does not call the other exports yet, so it does not check their answers yet.

## Writing a plugin

A crate that depends on `blossom-plugin` and nothing else, with `crate-type = ["cdylib"]`. It implements `Plugin` for a type that has a default value, and hands the type to the `plugin!` macro, which exports the four functions. The type must also be `Send`, because the macro keeps its value in a static. The value lives as long as the module stays loaded, so a plugin can remember things between calls; it starts again from its default when the module is loaded again. A host may load a module again at any time, and has to after a call that panicked or was cut off: the value was left in the middle of that call, and the SDK refuses every later call on it.

```rust
use blossom_plugin::{CONTRACT_VERSION, Contributions, Indicator, Plugin, PluginManifest};

#[derive(Default)]
struct Tally {
    count: u32,
}

impl Plugin for Tally {
    fn describe(&self) -> PluginManifest {
        PluginManifest {
            contract_version: CONTRACT_VERSION,
            display_name: "Tally".to_owned(),
            logo: None,
            contributions: Contributions {
                has_indicator: true,
                commands: Vec::new(),
                has_panel: false,
            },
        }
    }

    fn indicator(&mut self) -> Option<Indicator> {
        Some(Indicator {
            label: "Tally".to_owned(),
            value: self.count.to_string(),
        })
    }
}

blossom_plugin::plugin!(Tally);
```

`describe` is the only method a plugin must write. Until the plugin writes them, `indicator` and `command` answer with nothing and `panel` fails, which a plugin that declares no panel never sees. `plugins/tally` is a complete example with the three contributions; build it with `cargo build --package blossom-tally --target wasm32-unknown-unknown`.

A plugin in another language exports the same four functions through the Extism kit of that language and follows the JSON Schema.

## Sandbox

The host creates each plugin without WASI and without host functions. A plugin can compute; it cannot read files, open sockets, start processes, read the clock or draw a random number. Every capability a plugin gains later is a host function added on purpose, and a decision to record.

The host compiles a module each time it loads it and keeps no cache of compiled code on disk.

## What is missing

Where plugins are installed and discovered, when the host calls each export and how long it waits, which host functions a plugin may ask for, and how the output of a plugin reaches the notch state. They are the next tasks of [../roadmap/plugins.md](../roadmap/plugins.md). The host limits neither the size of a module nor its memory nor its time yet; that arrives with loading.

## Build note

The SDK cannot link a native test binary, because the Extism imports only exist inside a WASM host. Its crate disables unit tests and doc tests, and so does the sample. The sample compiles to nothing outside WASM, so a native build of the whole workspace still links.

A plugin is tested by loading it through the host. The tests of `crates/infrastructure` build the sample for `wasm32-unknown-unknown` themselves, with the cargo that runs them, and load the module that comes out. Modules that misbehave on purpose are written in the WebAssembly text format inside the tests. `rust-toolchain.toml` lists the target, so `bun run bootstrap` installs it.
