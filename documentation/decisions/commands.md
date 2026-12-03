# The core adds a fixed list of folders to the path of an adapter

**Status:** accepted

## Context

A configuration names an adapter by its command, such as `bun`. A process finds a command by name in the folders of `PATH`, which it inherits. Started from a terminal Blossom inherits the path of the shell. Started from Finder or at login it gets the path of the system, `/usr/bin:/bin:/usr/sbin:/sbin`, and `bun` is in none of those. Without this, a configuration meant for a Finder launch would have to give the command by its absolute path, see [configuration.md](configuration.md).

## Decision

The adapter host starts every adapter with a `PATH` made of the folders Blossom inherited, in their order and as they were written, followed by a short fixed list of folders where developer tools are installed. The list is in `crates/infrastructure/src/adapter/search.rs`:

| Folder | Holds |
|---|---|
| `~/.bun/bin` | Bun, from its own installer |
| `~/.local/bin` | Claude Code, from its own installer, and tools installed for one user |
| `/opt/homebrew/bin` | Homebrew on Apple silicon |
| `/usr/local/bin` | Homebrew on Intel, and tools installed by hand |

- **The system finds the command.** Blossom only sets the path of the adapter. The command is then found the way any command is: by name in those folders, in order, skipping what cannot be executed; or as a path when it has a slash, relative to the folder of the configuration file.
- **A folder the inherited path already has keeps its place** and is not added again.
- **The folders of the user are added only when `HOME` is an absolute folder.** Without a `PATH` at all, `/usr/bin:/bin` stands in for it.
- **A command that is in none of them is not found.** The answer for an unusual setup is an absolute path in the configuration, as before.

This decision is provisional, for the maintainer to confirm, and is listed in [Provisional decisions](../roadmap/README.md#provisional-decisions).

## Consequences

- A configuration that says `bun` starts from Finder on a Mac where Bun is where its installer or Homebrew puts it. The adapter file it runs, an argument, is still a path of its own: relative to the folder of the configuration, or absolute.
- Started from a terminal, the adapter command is found exactly where that terminal would find it, because the inherited folders come first. What the adapter starts sees four folders more at the end.
- Started from Finder, the order is not the one of a shell. A shell usually puts `/opt/homebrew/bin` and `~/.bun/bin` before `/usr/bin`; here the folders of the system come first, so a name that is in both, such as `python3` or `git`, is the system's, for the adapter and for what it starts. A folder the user can write to never comes before a folder of the system.
- The adapter of Claude Code starts `claude` for one thing on `main`: to read the plan limits, and only while the user turned on "Start command lines to read limits" in Settings > General, off by default. That `claude` talks to Anthropic with the user's account; see [../roadmap/limits.md](../roadmap/limits.md). It finds it by name in this path, which is why `~/.local/bin`, where Claude Code installs itself, is in the list. Started from Finder, it runs with Blossom's environment and not the one of a shell, so it may read another configuration than the user's terminal (*supposed*). No other adapter of this repository starts the tool it reports.
- On the branch `claude/acting` it also starts `claude` to run a session the user started from the notch, only while "Let Blossom act on the sessions of Claude Code" is on in Settings > Agents and only when the user starts a session or replies to one Blossom started: one process per session, four at most, kept open between turns and ended with the adapter. That is more than reading limits: the process works in the user's folder, runs tools and draws on the user's plan or key with every prompt. It is found by name in this same path, and an `ANTHROPIC_API_KEY` that only a shell exports reaches it only when Blossom was started from that shell. See [acting.md](acting.md#claude-code-starts-sessions-and-continues-only-its-own).
- A package of the app or of the catalog needs none of it to start: its runtime is named by its path inside the app, see [packages.md](packages.md). The list still serves the programs that adapter runs, such as `gh` for GitHub Actions.
- Nothing runs to build the list: no shell is started and no file is read.
- A tool installed by a version manager that only a shell sets up, such as nvm, is not found by name. Its shim folder can join the list when someone needs it.
- The list names folders of macOS and of Unix in general. Windows will need its own.
- An adapter still inherits the rest of Blossom's environment, not the one of a shell. A variable that only a shell sets, such as an API key exported in `~/.zshrc`, does not reach an adapter started from Finder.
- What was seen: a test starts an adapter that is only in `~/.local/bin` of a temporary home, with `/usr/bin:/bin` inherited, and the adapter finds a command next to it. The app was also started once from a terminal with the environment emptied down to `HOME` and the path Finder gives, with the mock configuration given by `BLOSSOM_CONFIGURATION`: it started `~/.bun/bin/bun` with the longer path. A launch from Finder itself, with the configuration in Application Support, is not tried by hand.
- Rejected: asking the user's login shell for its path, as editors do, for the path of an adapter. It is the most faithful, and it runs the user's shell configuration every time Blossom starts: that can be slow, can hang, can print or prompt, and differs per shell. It can replace the list later behind the same type.
- Finding the agents installed on the Mac does ask the login shell, once per launch and for 3 seconds at most, and only to look for commands; nothing it returns reaches the path of an adapter, which keeps the fixed list above. See [connecting.md](connecting.md).
- Rejected: starting every adapter through the login shell, for the same reasons, once per adapter.
- Rejected: Blossom searching the folders itself and starting what it finds. The system already does it, and does it right for a file that cannot be executed, an empty entry and a relative one.
- Rejected: leaving it to absolute paths. A fresh install could not start anything without the user finding where `bun` lives.
