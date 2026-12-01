# Plugins

The plugins of this repository, one folder each, with its README. How to write one is in [the guide](../documentation/plugins.md), and what the project accepts, what a review checks and the description of the pull request in [its section on contributing](../documentation/plugins.md#contributing-a-plugin).

This page and `index.json` are written by `bun run index` from what each plugin tells the host when it is loaded, and the lint fails when they are out of date. Network and Files are the hosts and paths its manifest asks for; Hidden are the hidden paths it declares it reads inside its folders; Sends are the hosts it declares it sends something it read to; Battery says whether its tests call the battery every plugin passes, which continuous integration runs.

| Plugin | What it shows | Network | Files | Hidden | Sends | Contributes | Battery |
|---|---|---|---|---|---|---|---|
| [Branch](branch/README.md) | The branch of the repository the user chose, read from its git metadata. | none | `~/.config/blossom/branch` | `.git`, `.git/HEAD` | none | indicator | yes |
| [Manifest](manifest/README.md) | The kind, the name and the version of the project the user chose, read from its manifest. | none | `~/.config/blossom/manifest/Cargo.toml`, `~/.config/blossom/manifest/package.json`, `~/.config/blossom/manifest/pyproject.toml` | none | none | indicator | yes |
| [News](news/README.md) | The headlines of the front page of Hacker News. | `hacker-news.firebaseio.com` | none | none | none | indicator, panel, Refresh | yes |
| [Outdated](outdated/README.md) | How many direct dependencies of the project the user chose have a newer major version on npm. | `registry.npmjs.org` | `~/.config/blossom/outdated/package.json` | none | `registry.npmjs.org` | indicator, panel, Check again | yes |
| [Releases](releases/README.md) | The latest release of a few tools a developer of agents uses, from GitHub. | `api.github.com` | none | none | none | indicator, panel, Refresh | yes |
| [Status](status/README.md) | The public status of the services a developer depends on. | `status.claude.com`, `status.openai.com`, `www.githubstatus.com` | none | none | none | indicator, panel, Refresh | yes |
| [Todos](todos/README.md) | The TODO and FIXME marks of a folder the user chose. | none | `~/.config/blossom/todos` | none | none | indicator, panel | yes |
| [Usage](usage/README.md) | The tokens Claude Code used on its latest day, read from its local logs. | none | `~/.claude/projects`, `~/.config/claude/projects` | none | none | indicator, panel | yes |
