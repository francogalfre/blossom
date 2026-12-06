<img src="documentation/media/banner.png" width="100%" alt="Blossom. Every coding agent you run, one glance away. Claude Code, Codex and 25 more agents, answered from the notch.">

<h4 align="center">
  <a href="https://blossm.sh">Website</a> ·
  <a href="https://blossm.sh/docs">Docs</a> ·
  <a href="#install">Install</a> ·
  <a href="plugins/README.md">Plugins</a> ·
  <a href="documentation/roadmap/README.md">Roadmap</a> ·
  <a href="documentation/changelog.md">Changelog</a>
</h4>

<p align="center">
  <a href="https://github.com/galfrevn/blossom/actions/workflows/ci.yml"><img src="https://shieldcn.dev/github/ci/galfrevn/blossom.svg?workflow=ci.yml&branch=main&variant=secondary&mode=dark&font=geist" alt="CI status" /></a>
  <a href="LICENSE"><img src="https://shieldcn.dev/github/license/galfrevn/blossom.svg?logo=lu:Scale&variant=secondary&mode=dark&font=geist" alt="MIT license" /></a>
  <a href="https://github.com/galfrevn/blossom/stargazers"><img src="https://shieldcn.dev/github/stars/galfrevn/blossom.svg?variant=secondary&mode=dark&font=geist" alt="GitHub stars" /></a>
  <br />
  <a href="#install"><img src="https://shieldcn.dev/badge/macOS-14%2B.svg?logo=apple&variant=secondary&mode=dark&font=geist" alt="macOS 14 or later" /></a>
  <a href="crates"><img src="https://shieldcn.dev/badge/core-Rust.svg?logo=rust&variant=secondary&mode=dark&font=geist" alt="Core in Rust" /></a>
  <a href="apps/macos"><img src="https://shieldcn.dev/badge/app-SwiftUI.svg?logo=swift&variant=secondary&mode=dark&font=geist" alt="App in SwiftUI" /></a>
  <a href="documentation/architecture/protocol.md"><img src="https://shieldcn.dev/badge/protocol-JSON--RPC.svg?logo=lu:Cable&variant=secondary&mode=dark&font=geist" alt="Adapters speak JSON-RPC" /></a>
</p>

<img src="documentation/media/hero.gif" width="100%" alt="A Mac desktop with an editor and the notch running Blossom: Claude Code, OpenCode and Codex start, Claude Code asks to edit a file and shows the diff, Codex asks to run the tests, each is allowed from the notch and a toast says when each one is done">

## Introduction

**Blossom** turns the MacBook notch into a control center for your coding agents, your CI pipelines and your own plugins. Bring any agent: adapters speak an open protocol, and nothing is tied to a vendor. Open source, MIT.

> [!NOTE]
> Blossom is in pre-release. Much of it was not tried by hand yet, and the [roadmap](documentation/roadmap/README.md) says what. The animation is the demo of [the website](https://blossm.sh); the stills come from the mock adapter of this repository.

## Features

- **Answer from the notch.** Edits, commands, plans and questions open below the notch by themselves, with the diff or the command before you answer. Your editor keeps the keyboard.
- **Every session in one list.** Rest the pointer on the notch to see what each agent is doing, by agent or by project, and jump to its terminal.
- **Connected in one click.** Blossom finds the agents on your Mac and adds its hooks beside yours. Disconnect gives the file back.
- **Pipelines.** Runs of GitHub Actions sit next to your agents, with their jobs as stages.
- **Make the notch yours.** [Plugins](plugins/README.md) add indicators, commands and panels. They run in a sandbox, written in Rust, JavaScript or AssemblyScript.
- **It acts only when you let it.** Starting, replying to and stopping sessions stay off until you turn them on, agent by agent.
- **Private by design.** No telemetry. See [what Blossom reads, keeps and sends](documentation/privacy.md).

<p align="center">
  <img src="documentation/media/request.png" width="49%" alt="A permission request in the notch: Codex asks to run the test suite, with Allow and Reject, and a second agent waiting">
  <img src="documentation/media/peek.png" width="49%" alt="Peek in the notch: two agents and their sessions, and the indicator of the Releases plugin under them">
</p>

## Install

Blossom runs on a Mac with Apple silicon and macOS 14 or later.

```sh
brew install galfrevn/blossom/blossom
```

Or download the [latest release](https://github.com/galfrevn/blossom/releases/latest). It is signed with a Developer ID and notarized by Apple, so its first launch only asks whether to open an app downloaded from the internet. The rest, updates and removal included, is in [installation.md](documentation/installation.md).

## Agents

Each agent connects through an adapter, a small process that speaks [JSON-RPC over stdio](documentation/architecture/protocol.md). Blossom connects the included ones with a click; any other agent needs an adapter, with `sdks/adapter` as the SDK and `adapters/mock` as a complete example.

<details>
<summary><b>Included adapters</b>, and what each answers from the notch</summary>

<br>

| Agent or service | Answered from the notch |
|---|---|
| [Claude Code](adapters/claude/README.md) | Permission requests and questions of one choice |
| [Codex](adapters/codex/README.md) | Approvals |
| [Gemini CLI](adapters/gemini/README.md) | Nothing, answered in the agent |
| [Cursor CLI](adapters/cursor/README.md) | Nothing, answered in the agent |
| [GitHub Copilot CLI](adapters/copilot/README.md) | Nothing, answered in the agent |
| [Antigravity CLI](adapters/antigravity/README.md) | Nothing, answered in the agent |
| [Grok Build](adapters/grok/README.md) | Nothing, answered in the agent |
| [Kiro CLI](adapters/kiro/README.md) | Permission requests |
| [Kimi Code](adapters/kimi/README.md) | Nothing, answered in the agent |
| [Mistral Vibe](adapters/vibe/README.md) | Nothing, answered in the agent |
| [Qoder CLI](adapters/qoder/README.md) | Permission requests |
| [Qwen Code](adapters/qwen/README.md) | Permission requests |
| [ZCode](adapters/zcode/README.md) | Permission requests |
| [Devin CLI](adapters/devin/README.md) | Permission requests |
| [CodeBuddy Code](adapters/codebuddy/README.md) | Nothing, answered in the agent |
| [Droid](adapters/droid/README.md) | Nothing, answered in the agent |
| [Codewhale](adapters/codewhale/README.md) | Nothing, answered in the agent |
| [Hermes Agent](adapters/hermes/README.md) | Nothing, answered in the agent |
| [Trae](adapters/trae/README.md) | Nothing, answered in the agent |
| [QoderWork](adapters/qoderwork/README.md) | Nothing, answered in the agent |
| [QwenWork](adapters/qwenwork/README.md) | Nothing, answered in the agent |
| [Pi](adapters/pi/README.md) | Nothing, Pi asks for no permission |
| [Oh My Pi](adapters/omp/README.md) | Plan reviews |
| [Gajae-Code](adapters/gjc/README.md) | Nothing, answered in the agent |
| [Amp](adapters/amp/README.md) | Nothing, Amp asks for no permission an extension can see |
| [MiMoCode](adapters/mimo/README.md) | Nothing, answered in the agent |
| [OpenCode](adapters/opencode/README.md) | Permission requests and questions of one choice |
| [GitHub Actions](adapters/actions/README.md) | A run waiting for a review opens GitHub |

Every one shows its sessions and their status. Most adapters were written from the documentation or the source of their agent and not run against the real tool yet: the guide of each says what it shows, how it was tried and how to remove its hooks. The logos are trademarks of their holders; see [trademarks.md](documentation/trademarks.md).

</details>

## Build from source

You need Xcode 16 or later, [Bun](https://bun.sh), [rustup](https://rustup.rs) and [Homebrew](https://brew.sh).

```sh
git clone https://github.com/galfrevn/blossom.git && cd blossom
bun install && bun run bootstrap && bun run dev
```

`dev` runs the app with the mock adapter, which plays a scene of invented agents in the notch. To use your own agents, run `bun run build` and open `apps/macos/build/Build/Products/Debug/Blossom.app`. The rest is in [contributing.md](documentation/contributing.md).

## Learn more

- [Documentation](documentation/README.md): vision, architecture, decisions and design.
- [Plugin guide](documentation/plugins.md): from `bun run plugin <name>` to a module added in settings.
- [Privacy](documentation/privacy.md) and [permissions](documentation/permissions.md): what Blossom asks of macOS, and what plugins ask of you.
- [Contributing](documentation/contributing.md): setup, the loop, commits and pull requests.
- [License](LICENSE): MIT. A fork takes a name and an icon of its own; see [forks.md](documentation/forks.md).
