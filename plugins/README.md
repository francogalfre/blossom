# Plugins

The plugins of this repository, one folder each, with its README. How to write one is in [the guide](../documentation/plugins.md), and what the project accepts, what a review checks and the description of the pull request in [its section on contributing](../documentation/plugins.md#contributing-a-plugin).

This page and `index.json` are written by `bun run index` from what each plugin tells the host when it is loaded, and the lint fails when they are out of date. Network is the hosts its manifest asks for and Sends those it may post to and send what it read to; Token is the host Blossom adds the token of the user to, the form of the header, and whether also when the plugin posts, which needs a grant of its own; Files are the paths it asks for and Folders the folders it asks the user to choose; Hidden are the hidden paths it declares in its `Cargo.toml` that it reads inside them; Settings are the keys of the settings the user fills in; Battery says whether its tests call the battery every plugin passes, which continuous integration runs.

| Plugin | What it shows | Network | Sends | Token | Files | Folders | Hidden | Settings | Contributes | Battery |
|---|---|---|---|---|---|---|---|---|---|---|
| [Branch](branch/README.md) | The branch of the repository the user chose, read from its git metadata. | none | none | none | none | `repository` | `.git`, `.git/HEAD` | none | indicator | yes |
| [Linear](linear/README.md) | The issues of Linear assigned to the user, read with a token Blossom keeps. | `api.linear.app` | `api.linear.app` | `api.linear.app`, as authorization, also when it posts | none | none | none | none | indicator, panel, Refresh | yes |
| [Manifest](manifest/README.md) | The kind, the name and the version of the project the user chose, read from its manifest. | none | none | none | `~/.config/blossom/manifest/Cargo.toml`, `~/.config/blossom/manifest/package.json`, `~/.config/blossom/manifest/pyproject.toml` | none | none | none | indicator | yes |
| [News](news/README.md) | The headlines of the front page of Hacker News. | `hacker-news.firebaseio.com` | none | none | none | none | none | none | indicator, panel, Refresh | yes |
| [Outdated](outdated/README.md) | How many direct dependencies of the project the user chose have a newer major version on npm. | `registry.npmjs.org` | `registry.npmjs.org` | none | `~/.config/blossom/outdated/package.json` | none | none | none | indicator, panel, Check again | yes |
| [Releases](releases/README.md) | The latest release of a few tools a developer of agents uses, from GitHub. | `api.github.com`, `github.com` | none | none | none | none | none | `repositories` | indicator, panel, Refresh | yes |
| [Codex usage](rollouts/README.md) | The tokens Codex used today, by project, and the limits of its plan, from its logs. | none | none | none | `~/.codex/archived_sessions`, `~/.codex/sessions` | `sessions` | none | none | indicator, panel | yes |
| [Status](status/README.md) | The public status of the services a developer depends on. | `status.claude.com`, `status.openai.com`, `www.githubstatus.com` | none | none | none | none | none | none | indicator, panel, Refresh | yes |
| [Todos](todos/README.md) | The TODO and FIXME marks of a folder the user chose. | none | none | none | none | `folder` | none | none | indicator, panel | yes |
| [Usage](usage/README.md) | The tokens Claude Code used on its latest day, read from its local logs. | none | none | none | `~/.claude/projects`, `~/.config/claude/projects` | `projects` | none | none | indicator, panel | yes |
