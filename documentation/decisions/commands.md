# The core finds adapter commands in a fixed list of folders

**Status:** accepted

## Context

A configuration names an adapter by its command, such as `bun`. A process finds a command by name in the folders of `PATH`, which it inherits. Started from a terminal Blossom inherits the path of the shell. Started from Finder, at login or by another app it gets the path of the system, `/usr/bin:/bin:/usr/sbin:/sbin`, and `bun` is in none of those. Until now a configuration meant for a Finder launch had to use absolute paths, see [configuration.md](configuration.md).

The same holds one level down: the Claude Code adapter is started with `bun` and may start `claude` itself, with the path Blossom gave it.

## Decision

The adapter host searches a command by name in the folders of the inherited `PATH`, in their order, and then in a short fixed list of folders where developer tools are installed:

| Folder | Holds |
|---|---|
| `~/.bun/bin` | Bun, from its own installer |
| `~/.local/bin` | Claude Code, from its own installer, and tools installed for one user |
| `/opt/homebrew/bin` | Homebrew on Apple silicon |
| `/usr/local/bin` | Homebrew on Intel, and tools installed by hand |

- **The inherited path comes first.** Started from a terminal, Blossom finds exactly what that terminal would.
- **The adapter gets the same list as its `PATH`**, so what it starts is found the same way.
- **A command with a slash is a path** and is not searched: absolute as it is, relative to the folder of the configuration file.
- **A command that is in none of them is not found.** The answer for an unusual setup is an absolute path in the configuration, as before.

The owner had this as an open question and delegated it. It was decided while he was away and is listed in [../roadmap/README.md](../roadmap/README.md).

## Consequences

- The mock and the Claude Code configurations work from Finder on a Mac with the usual installs, without absolute paths.
- Nothing runs to find a command: the search reads folders, takes no time worth measuring and cannot hang.
- A tool installed by a version manager that only a shell sets up, such as nvm, is not found by name. Its shim folder can join the list when someone needs it; the list is one constant in `crates/infrastructure/src/adapter/search.rs`.
- The list names folders of macOS and of Unix in general. Windows will need its own.
- An adapter still inherits the rest of Blossom's environment, not the one of a shell. A variable that only a shell sets, such as an API key exported in `~/.zshrc`, does not reach an adapter started from Finder.
- Rejected: asking the user's login shell for its path, as editors do. It is the most faithful, and it runs the user's shell configuration every time Blossom starts: that can be slow, can hang, can print or prompt, and differs per shell. It can replace the list later behind the same function.
- Rejected: starting every adapter through the login shell, for the same reasons, once per adapter.
- Rejected: leaving it to absolute paths. A fresh install could not start anything without the user finding where `bun` lives.
