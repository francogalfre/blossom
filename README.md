# Blossom

A control center for AI coding agents that lives in the MacBook notch. Open source, MIT.

Blossom shows which agents are running, tells you when one needs you, and stays out of the way the rest of the time. It works with any agent: an external adapter is a small process that speaks JSON-RPC over stdio, in any language.

## What it does today

Blossom is built from source and has no release yet. Much of what is below has not been tried by hand. [documentation/roadmap/README.md](documentation/roadmap/README.md) says what is done, what was not tried by hand, and what is left.

- **The notch.** Tiles of the running agents next to the notch, or next to a virtual notch Blossom draws on a screen without one, with a badge for the most urgent state. A toast when a session is done, fails or needs you, with an optional sound and trackpad tap. Peek lists the sessions under the pointer, detail shows one session, live shows the one working session on both sides of the notch, and a context menu sits on the ear. It hides behind a full screen app and, if you ask, until something needs you.
- **Requests.** A permission request or a question of an agent opens its panel without taking the keyboard, and you answer it with a click, or with a key once the pointer armed the panel: an option of a question answers to `1` to `4`.
- **Command bar.** A global shortcut, `⌥ Space` by default, opens a search over requests, sessions, the commands of plugins and Blossom's own actions.
- **Settings.** General, Shortcuts, Agents, Plugins and About panes. Adapters and plugins are added, turned on and off and removed there.
- **First launch.** Three steps in the notch: welcome, agents and opening at login.
- **Adapters.** A mock with fictional agents and a mock pipeline; Claude Code, with its permission requests and its questions of one choice answered from Blossom; Codex, with its approvals answered from Blossom; Gemini CLI, whose confirmations are answered in Gemini CLI; the Cursor CLI, whose approvals stay in Cursor; OpenCode 2, through its own background service, with its permission requests and its questions of one choice answered from Blossom; and GitHub Actions, through your own `gh`. The Codex, Gemini CLI, Cursor CLI and OpenCode adapters were built from source, bundles and documentation and have not been run against the real tools.
- **Plugins.** WASM modules in a sandbox that add an indicator at the foot of peek, commands in the command bar and a panel, with the network and files only once you grant them. A sample, `plugins/tally`, a count, and plugins of use: the status of GitHub, Claude and OpenAI, the branch of a repository, the todos of a project, the tokens Claude Code used today, the kind and version of a project, the latest releases of the tools of the agents, the headlines of Hacker News and the dependencies of a project a major version behind on npm.

## Requirements

- macOS 14 or later, Xcode 16 or later
- [Bun](https://bun.sh), [rustup](https://rustup.rs) and [Homebrew](https://brew.sh)

## Getting started

```sh
bun install
bun run bootstrap
bun run dev
```

`bootstrap` installs the pinned Rust toolchain, xcodegen, periphery, cargo-machete and the git hooks. `dev` builds everything and runs the app with the mock adapter. Other configurations of the mock, such as five agents or a pipeline, are in [documentation/contributing.md](documentation/contributing.md).

## Connecting your agents

Each adapter has its own guide: how to run Blossom with it, how to install and remove its hooks, and what is left to check by hand.

| Agent or service | Guide |
|---|---|
| Claude Code | [adapters/claude/README.md](adapters/claude/README.md) |
| Codex | [adapters/codex/README.md](adapters/codex/README.md) |
| Gemini CLI | [adapters/gemini/README.md](adapters/gemini/README.md) |
| Cursor CLI | [adapters/cursor/README.md](adapters/cursor/README.md) |
| OpenCode | [adapters/opencode/README.md](adapters/opencode/README.md) |
| GitHub Actions | [adapters/actions/README.md](adapters/actions/README.md) |

Any other agent needs an adapter. [documentation/architecture/protocol.md](documentation/architecture/protocol.md) is the contract, `sdks/adapter` the TypeScript SDK, and `adapters/mock` a complete example.

## Writing a plugin

A plugin is a Rust crate built for `wasm32-unknown-unknown` with `sdks/plugin`, a package in AssemblyScript, the syntax of TypeScript compiled to WebAssembly, with `sdks/assemblyscript`, or a module in any language that Extism supports. `bun run plugin <name>` starts one in `plugins/<name>` from `sdks/template`, and `bun run plugin <name> assemblyscript` from `sdks/assemblyscript/template`. The guide, from that command to a module installed from settings, is [documentation/plugins.md](documentation/plugins.md); the contract, the limits and the permissions are in [documentation/architecture/plugins.md](documentation/architecture/plugins.md), and `sdks/harness` tests a plugin through the real host. `plugins/tally` is the sample; add the module it builds with "Add plugin" in the Plugins pane of settings.

## Commands

| Command | What it does |
|---|---|
| `bun run generate` | UniFFI bindings, protocol JSON Schema, Xcode project |
| `bun run build` | Builds every workspace |
| `bun run lint` | Linters, unused-code checks and the naming check |
| `bun run format` | Formats Rust, TypeScript and Swift |
| `bun run test` | Rust, Swift and adapter tests |
| `bun run plugin <name>` | Starts a plugin in `plugins/<name>` from the template; add `assemblyscript` to write it in AssemblyScript |

## Layout

| Path | What lives there |
|---|---|
| `apps/macos` | SwiftUI and AppKit app |
| `crates/domain` | Entities and value objects |
| `crates/application` | State, reducer, use cases and ports |
| `crates/infrastructure` | Adapter host, plugin host, configuration storage |
| `crates/protocol` | JSON-RPC message types, the plugin contract and their JSON Schema |
| `crates/bridge` | UniFFI facade and xcframework build |
| `sdks/adapter` | TypeScript SDK to write adapters |
| `sdks/plugin` | Rust SDK to write WASM plugins |
| `sdks/harness` | Rust crate that runs a plugin through the real host in its tests |
| `sdks/template` | The plugin `bun run plugin` copies to start a new one |
| `adapters/mock` | Adapter that fakes agents, and a fake pipeline |
| `adapters/claude` | Adapter for Claude Code |
| `adapters/codex` | Adapter for Codex |
| `adapters/gemini` | Adapter for Gemini CLI |
| `adapters/cursor` | Adapter for the Cursor CLI |
| `adapters/opencode` | Adapter for OpenCode |
| `adapters/actions` | Adapter for GitHub Actions |
| `plugins/tally` | Sample plugin: a count |
| `plugins/status` | Plugin: the status of GitHub, Claude and OpenAI |
| `plugins/branch` | Plugin: the branch of a repository the user chooses |
| `plugins/todos` | Plugin: the todos of a project the user chooses |
| `plugins/usage` | Plugin: the tokens Claude Code used today, by project |
| `plugins/manifest` | Plugin: the kind, name and version of a project the user links |
| `plugins/releases` | Plugin: the latest release of up to three GitHub repositories, Claude Code, Codex and Gemini CLI by default |
| `plugins/news` | Plugin: the headlines of the front page of Hacker News |
| `plugins/outdated` | Plugin: the dependencies of a project a major version behind on npm |

## Documentation

Everything is in [documentation/](documentation/README.md): vision, architecture, decisions, roadmap and how to contribute.

## Trademarks

Blossom ships the logos of other products to identify their sessions. Each one is a trademark of its holder and implies no endorsement. The notice and the source of every logo are in [documentation/trademarks.md](documentation/trademarks.md).
