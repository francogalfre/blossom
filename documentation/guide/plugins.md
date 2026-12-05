# Plugins

A plugin is a sandboxed module that adds an indicator, commands and a panel to Blossom, written in Rust, AssemblyScript or JavaScript.

![A row of painted tiles, each a plugin](/docs/tiles.jpg)

## What a plugin can contribute

- **Indicator** — a neutral chip at the foot of peek: a label and a value, asked again about once a minute.
- **Commands** — a group of its own in the command bar (<kbd>⌥</kbd> <kbd>Space</kbd>); each answers with nothing or with a panel.
- **Panel** — a panel of the notch built from structured blocks: rows, chips, code, buttons, meters and links.

A plugin describes, Blossom draws: no markup, no image, no color, no font. It never acts by itself — the host asks it when the user opens peek, picks a command or opens its panel — and it starts with no access at all. Anything that drives an agent is an adapter, not a plugin.

## Included plugins

| Plugin | Language | What it shows |
|---|---|---|
| [`status`](../../plugins/status/README.md) | Rust | Whether GitHub, Claude and OpenAI work |
| [`branch`](../../plugins/branch/README.md) | Rust | The branch of a repository you choose |
| [`todos`](../../plugins/todos/README.md) | Rust | The `TODO` and `FIXME` marks of a folder |
| [`usage`](../../plugins/usage/README.md) | Rust | Claude Code tokens and their cost |
| [`rollouts`](../../plugins/rollouts/README.md) | Rust | The same for Codex, with its plan limits |
| [`manifest`](../../plugins/manifest/README.md) | Rust | The kind, name and version of a project |
| [`releases`](../../plugins/releases/README.md) | Rust | The latest releases of agent tools |
| [`news`](../../plugins/news/README.md) | Rust | The headlines of Hacker News |
| [`outdated`](../../plugins/outdated/README.md) | Rust | Dependencies a major version behind |
| [`linear`](../../plugins/linear/README.md) | Rust | The Linear issues assigned to you |
| [`reviews`](../../plugins/reviews/README.md) | Rust | The pull requests waiting for your review |
| [`vercel`](../../plugins/vercel/README.md) | Rust | Your latest Vercel deployments |
| [`coins`](../../plugins/coins/README.md) | JavaScript | The price of the coins of your setting |
| [`weather`](../../plugins/weather/README.md) | JavaScript | The weather of the city of your setting |
| [`clocks`](../../plugins/clocks/README.md) | JavaScript | The time in the cities of your setting |
| [`countdown`](../../plugins/countdown/README.md) | JavaScript | How long until a date of your setting |
| [`focus`](../../plugins/focus/README.md) | JavaScript | A pomodoro that alerts when it ends |
| [`breaks`](../../plugins/breaks/README.md) | JavaScript | A reminder to stand up within your hours |

Every one of them is browsable in **Settings → Plugins → Browse the catalog**, and `plugins/tally` is the sample of the contract.

## Guides

| Page | What it covers |
|---|---|
| [Building a plugin](plugins/building.md) | Scaffold, the four exports, the blocks and the manifest |
| [Capabilities and limits](plugins/capabilities.md) | The sandbox, every permission and every limit |
| [Testing and publishing](plugins/publishing.md) | The harness, local install and the signed catalog |
| [Plugin architecture](architecture/plugins.md) | The host, the contract and the security boundaries |

> [!TIP]
> Merging a plugin to `main` publishes it: there are no accounts and no upload, and what users download is always built from the code of this repository.
