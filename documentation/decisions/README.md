# Decisions

Why Blossom is built the way it is. One decision per file, so changes made in parallel never edit the same one.

Read the decision before changing what it covers. A decision is not a suggestion: to go against one, replace it with a new decision first.

## Index

| Decision | In one line |
|---|---|
| [core.md](core.md) | Business rules live in a Rust core shared by every platform. |
| [layers.md](layers.md) | Clean architecture, with one crate or target per layer. |
| [state.md](state.md) | One state, one pure reducer, projections for rendering. |
| [modes.md](modes.md) | The core decides the mode of the notch; the app reports time and the pointer. |
| [native.md](native.md) | The macOS app is fully native and holds no business rules. |
| [bridge.md](bridge.md) | UniFFI exposes the core, with its own FFI records. |
| [adapters.md](adapters.md) | Agents connect through external processes speaking JSON-RPC, after ACP. |
| [packages.md](packages.md) | An adapter of Blossom is a package of one JavaScript file, run by the Bun the app brings, from the app or from the catalog. |
| [socket.md](socket.md) | Claude Code hooks reach the adapter over a socket in the user's folder. |
| [connecting.md](connecting.md) | Blossom writes the hooks of an agent into its configuration only when the user connects it, with a copy and an atomic write. |
| [module.md](module.md) | An agent without hooks of the shell is connected by one module of Blossom's own, which only reports, sends a few fields and never blocks the agent. |
| [removal.md](removal.md) | `Blossom --uninstall` says what it will remove, asks, and takes out the hooks with the code of Disconnect; the backups stay. |
| [plugins.md](plugins.md) | In-process extensions are WASM modules in an Extism sandbox. |
| [contributions.md](contributions.md) | A plugin describes an indicator, commands and a panel; Blossom draws them. |
| [contract.md](contract.md) | A plugin exports four functions and builds a panel from four kinds of block. |
| [blocks.md](blocks.md) | A plugin panel says a state, an amount and a page to open, drawn by Blossom. |
| [installation.md](installation.md) | Plugins are files in one folder, off until the user turns them on. |
| [asking.md](asking.md) | The host asks a plugin only when the user does something, and cuts off one that is slow. |
| [permissions.md](permissions.md) | A plugin reaches only the hosts and the paths its manifest asks for and the user granted. |
| [listing.md](listing.md) | A plugin granted a folder can list it, one level, without following links. |
| [windows.md](windows.md) | A plugin reads a file of any size one window of 1 MiB at a time. |
| [credentials.md](credentials.md) | A plugin uses a token the user keeps in the Keychain and Blossom adds to its requests; the plugin never sees it. |
| [sending.md](sending.md) | A plugin may post JSON of 64 KiB at most to a host it declares it sends to. |
| [settings.md](settings.md) | A plugin declares settings of one line the user fills in, read without a permission, and a setting never widens what it may reach. |
| [folders.md](folders.md) | A plugin reads a folder the user chose in settings by its name, and choosing is the grant. |
| [headers.md](headers.md) | A plugin names the headers of an answer it wants back, plain and never a cookie. |
| [javascript.md](javascript.md) | A plugin in JavaScript runs in one engine Blossom brings, pinned by its hash, which alone gets the relaxations it needs. |
| [clock.md](clock.md) | A plugin reads the time, in seconds and with the offset of the local time, without a permission. |
| [alerts.md](alerts.md) | A plugin of version 2 of the contract draws timers Blossom moves, wakes at a time it sets and alerts with the user's grant, and keeps a small text of its own. |
| [prices.md](prices.md) | The usage plugins estimate a cost from a dated list of official prices they carry, and say `≥` for what they cannot price. |
| [conformance.md](conformance.md) | Every plugin passes one battery of rules, run by the harness from what the plugin says. |
| [catalog.md](catalog.md) | The catalog is static files on GitHub Pages, signed and deployed by continuous integration when a change is merged into `main`, and Blossom trusts only that signature, for plugins and for adapters, which it installs only from there, never updates by itself, and tries before it drops the version before. |
| [pipelines.md](pipelines.md) | A pipeline is a session with stages. |
| [services.md](services.md) | A CI/CD service is announced in the list of agents. |
| [actions.md](actions.md) | GitHub Actions is read through the user's own `gh`, and nothing is written to GitHub. |
| [centered.md](centered.md) | Every shape that grows from the notch is centered on it. |
| [threads.md](threads.md) | The core uses threads, not an async runtime. |
| [configuration.md](configuration.md) | One JSON file lists the adapters. |
| [commands.md](commands.md) | The core adds a fixed list of folders to the path of an adapter. |
| [lifecycle.md](lifecycle.md) | The core keeps the adapters in the notch state, turns them on and off, and says why one stopped. |
| [preferences.md](preferences.md) | The core owns the preferences and writes them into that file. |
| [login.md](login.md) | Blossom opens at login only after the user turns it on in settings, and only a release build reconciles. |
| [focus.md](focus.md) | The notch never takes keyboard focus by itself. |
| [keys.md](keys.md) | Keys reach the notch only while the pointer armed it or the user asked for it. |
| [quit.md](quit.md) | `⌘Q` does not quit Blossom while the notch has the keyboard. |
| [recording.md](recording.md) | The system's shortcuts are turned off while a shortcut is recorded only if that needs no permission. |
| [registration.md](registration.md) | The command shortcut is a Carbon hot key, found by the name of its key on the current layout. |
| [opening.md](opening.md) | A request opens its panel by itself; no toast comes first. |
| [questions.md](questions.md) | A question travels as the form elicitation of ACP, one property for each question. |
| [content.md](content.md) | A request may carry what it would do, kept only while it waits and shown only in its panel. |
| [inbox.md](inbox.md) | With two or more things waiting, one list of what needs you opens in place of the request panel, in the order of attention, and answers the short ones in their row. |
| [place.md](place.md) | A session may say which terminal it runs in, and Blossom uses it only to go there when asked. |
| [jumping.md](jumping.md) | A jump follows a plan the core makes, and the app runs it with values it never puts into code. |
| [changes.md](changes.md) | When a turn ends, Blossom may say which files the repository of the session holds uncommitted and their lines, never their content, in the reply panel, detail and as a count in the inbox. |
| [git.md](git.md) | Blossom runs `git` from four fixed places, with an environment of its own, and lets no repository run a program. |
| [acting.md](acting.md) | Blossom may ask an agent to continue, stop or start, per agent, off by default, and only what its adapter declares. |
| [worktree.md](worktree.md) | Blossom makes a new worktree itself, next to the repository on a branch `blossom/<name>`, for every agent, and removes one only on a second press when nothing would be lost. |
| [theme.md](theme.md) | Every visual value lives in the theme. |
| [priority.md](priority.md) | Needs you outranks failed, which outranks done. |
| [sessions.md](sessions.md) | Done means it is the user's turn; a subagent belongs to its session. |
| [detail.md](detail.md) | Detail shows what an adapter sends of a turn, within fixed limits, with no preference. |
| [subagents.md](subagents.md) | The number of subagents shows only while its session works. |
| [hooks.md](hooks.md) | Claude Code sends the folder, its tool calls and its subagents, and no output. |
| [names.md](names.md) | A session is named after the first line of its first prompt and its repository, its branch follows it, a step says what it does, and a title given by hand in peek wins while the session lives. |
| [grouping.md](grouping.md) | Peek groups its sessions by agent or by project, a preference; by project, what needs you comes first and a project with nothing alive folds. |
| [surfaces.md](surfaces.md) | Everything that grows from the notch is black, in both themes. |
| [accent.md](accent.md) | The accent marks focus and selection, nothing else. |
| [density.md](density.md) | Compact density, with a floor of eleven points. |
| [launch.md](launch.md) | First launch happens in the notch, without a window. |
| [introduction.md](introduction.md) | The core introduces Blossom once in three steps, connects the agents the user marks, and writes the first configuration to know it did. |
| [logos.md](logos.md) | A logo is a one-color shape, sent by the adapter or named from the catalog. |
| [monorepo.md](monorepo.md) | Bun workspaces and Turborepo drive all three languages. |
| [landing.md](landing.md) | The landing page is a Next.js app in the monorepo, with the files of a page next to it. |
| [project.md](project.md) | The Xcode project is generated and never committed. |
| [naming.md](naming.md) | File and folder names are one lowercase word. |
| [comments.md](comments.md) | Code carries no comments. |
| [lean.md](lean.md) | Write only what is needed now, and let tooling enforce it. |
| [instructions.md](instructions.md) | A rule a program can check is a check; `CLAUDE.md` keeps only what no check can see. |
| [linting.md](linting.md) | oxlint and oxfmt for TypeScript. |
| [commits.md](commits.md) | Lowercase conventional commits, no co-authors. |
| [distribution.md](distribution.md) | A Homebrew cask in a tap of the project and updates with Sparkle, from releases the maintainer publishes. |
| [signing.md](signing.md) | Releases are signed with a Developer ID and notarized; other builds stay ad hoc. |
| [language.md](language.md) | English only, through a String Catalog. |

## When to record one

Record a decision when all three are true:

1. It is hard to reverse.
2. A future reader would wonder why it was done this way.
3. There was a real alternative.

Choosing a variable name is not a decision. Choosing a dependency, a boundary, a protocol shape or a rule is.

## Format

Name the file after the subject, one lowercase word. Keep it short.

```markdown
# Title that states the decision

**Status:** accepted

## Context

What forced a choice.

## Decision

What was chosen.

## Consequences

What follows, good and bad. What was rejected and why.
```

Status is `accepted` or `replaced by <file>`. A decision is never deleted or rewritten to say the opposite: write the new one and mark the old one replaced. Add the new file to the index in the same change.
