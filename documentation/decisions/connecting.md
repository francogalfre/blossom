# Blossom writes the hooks of an agent into its configuration only when the user connects it

**Status:** accepted. The maintainer decided it.

## Context

Claude Code, Codex, Gemini CLI, the Cursor CLI, GitHub Copilot CLI and Antigravity CLI report to their adapters through hooks, entries of a configuration file of the agent itself. Until now Blossom never edited that file: each adapter README gave `jq` commands that wrote a merged copy for the user to review and put in place, and seeing a real session meant starting the app with a configuration file named by hand. The maintainer wants a user who installs Blossom to connect their agents with one click, and does not want them to edit files.

The file is the user's. It holds their own hooks and, for Claude Code and Gemini CLI, every other setting, sometimes secrets. Antigravity keeps the hooks of the user, for its app, its CLI and its IDE, in one file that Blossom shares with them. What Blossom writes there runs in every session of the agent.

This replaces the rule "Blossom never edits that file" of the adapter READMEs and "Blossom writes nothing" of [../roadmap/adapter.md](../roadmap/adapter.md).

## Decision

Blossom writes the configuration of another agent only when the user asks for it, and only Blossom's own entries. The safety lies underneath and is not shown: the introduction says nothing about files, and shows no diff and no confirmation.

### When it writes

Only after an explicit action of the user:

- **Continue** on the agents step of the introduction connects every agent that is marked, see [introduction.md](introduction.md).
- In Settings > Agents: the switch of an agent that is found but not connected connects it; **Repair** and **Try again** connect it again; **Disconnect**, in the block an included agent shows while its switch is off, removes what Blossom put there. Turning the switch off only stops the adapter: the hooks stay and post nothing.

Nothing else writes: not a launch, not an inspection, not opening a pane, not an update from the catalog. Inspecting reads.

The template comes from the package the adapter host would run for that agent, chosen with the same trust: the one Blossom includes, or a newer one installed from the signed catalog. A package written by hand in the folder of the catalog is never used. When the version chosen is revoked, connecting writes nothing and the host does not start it either; Disconnect still takes Blossom's entries out. Whatever a package declares, Blossom writes only into the file of the table below for its agent, only a template whose bytes match the digest of its manifest, and only a template whose root holds `hooks`, or for Antigravity `blossom`, and `version`, which the Cursor CLI and Copilot CLI need; anything else is refused as a missing template. When an update brings other templates, the next inspection finds the hooks outdated and the row offers **Repair**, which writes those of the version that runs.

### What it writes, and where

| Agent | File | What goes there |
|---|---|---|
| Claude Code | `~/.claude/settings.json` | The `hooks` of the template of the `claude` package, `adapters/claude/settings.json` in this repository |
| Codex | `~/.codex/hooks.json` | The `hooks` of the template of the `codex` package, `adapters/codex/hooks.json` in this repository. `CODEX_HOME` is not followed |
| Gemini CLI | `~/.gemini/settings.json` | The `hooks` of the template of the `gemini` package, `adapters/gemini/settings.json` in this repository. `GEMINI_CLI_HOME` is not followed |
| Cursor CLI | `~/.cursor/hooks.json` | The `hooks` of the template of the `cursor` package, `adapters/cursor/hooks.json` in this repository |
| GitHub Copilot CLI | `~/.copilot/hooks/blossom.json` | The `hooks` of the template of the `copilot` package, `adapters/copilot/hooks.json` in this repository: a file of Blossom's own, which Copilot CLI loads with the other files of `~/.copilot/hooks`, so no file of the user is merged. `COPILOT_HOME` is not followed |
| Antigravity CLI | `~/.gemini/config/hooks.json` | The key `blossom` of the template of the `antigravity` package, `adapters/antigravity/hooks.json` in this repository: the keys of that file are names of hooks, each holding its events, so Blossom's hooks are the one key named after it, added after the hooks of the user. It is not the file of Gemini CLI, `~/.gemini/settings.json`, and each keeps its backups apart |
| OpenCode | Nothing | The adapter connects to the service of OpenCode as one more client |
| GitHub Actions | Nothing | The repositories the user picks become the arguments of the adapter |

Connecting also adds the adapter to Blossom's own configuration, as `{ "package": "<name>" }`, and starts it. It is added only once its hooks are in place. The file each template goes into, the template itself and the program looked for come from the package, through the port of [../architecture/adapters.md](../architecture/adapters.md); Blossom also refuses a target that is absolute or leaves the home folder.

### What is Blossom's

A hook is Blossom's when its `command` contains `--unix-socket "$HOME/Library/Application Support/Blossom/<name>/socket"`, where `<name>` is `claude`, `codex`, `gemini`, `cursor`, `copilot` or `antigravity`: the way every hook of the adapter posts to its socket. A hook of the user that only mentions the socket, such as one that tests whether it exists, is the user's.

- **Grouped shape** (Claude Code, Codex, Gemini CLI): an event holds groups, each with a list of hooks. A group whose hooks are all Blossom's is Blossom's. A hook of Blossom's inside a group of the user is taken out on its own, and the group stays with the user's hooks in it.
- **Flat shape** (Cursor CLI, Copilot CLI): an event holds hooks; each one is Blossom's or not.
- **Named shape** (Antigravity CLI): the events are under the key `blossom` of the root, not under `hooks`, and every other key of the root is a hook of the user, kept whole. An item of an event that holds `hooks` is a group, as in the grouped shape, and any other item a hook, as in the flat shape. What the user adds inside `blossom`, `"enabled": false` among it, stays theirs.

So Disconnect removes Blossom's entries also after the user edited one, as long as it still names the socket.

### What it refuses

The file is left exactly as it was, and the row of the agent in Settings says why in one sentence, when:

- it is not strict JSON: comments, a trailing comma, a key given twice or a byte order mark. Gemini CLI and the Cursor CLI accept comments; Blossom does not keep them, so it does not touch such a file;
- its root is not an object, `hooks`, or `blossom` for Antigravity, is not an object, or an event Blossom uses is not a list;
- it is larger than 8 MiB, has other hard links (a rename would leave them with the old content), is not a regular file, is a link to nothing or a folder, belongs to another user, is read-only (the owner may not write it), cannot be read, or is not UTF-8. A file of nothing but the whitespace of JSON is blank; any other content that is not JSON is refused.

### Connecting, which is also repairing

Connecting makes Blossom's hooks equal to the template of the adapter.

- When they already are, nothing is written.
- Otherwise Blossom's entries are taken out and the template's are appended after the user's in each event. An event the file lacks is added at the end of `hooks`, and `hooks` at the end of the root.
- Every byte of the user's own entries is kept, in its place: the edit replaces text between positions of the file, it does not serialize the file again. The text between two kept entries is the text the file had before the second of them, blank lines included, so Disconnect after Connect gives the file back as it was, apart from the case of an empty list below. The indentation unit of the file and its line endings, `\r\n` included, are followed for what is added.
- A missing or blank file is created with the template alone, with the mode `0600`; a missing folder is created with `0700`.

### Copy and atomic write

- **Backup.** Before any write over a file that exists, its bytes are copied to `~/Library/Application Support/Blossom/backups/<name>/<stamp>.json`, where the stamp is the moment in UTC, such as `20261201T214530Z`. The copy has the mode `0600` in a folder of `0700`, is never overwritten, and is not deleted by Blossom unless the user removes Blossom with `--remove-backups`, see [removal.md](removal.md). When `backups`, its folder or the folder of the agent is a symbolic link, nothing is created and nothing is written; when the copy fails, nothing is written.
- **Atomic.** The new content goes to a temporary file, `.<file>.blossom-<pid>`, next to the real file, created only if no file has that name, with the same mode, and flushed to disk. Before the rename the original is read again; if it changed meanwhile, the temporary file is removed and nothing is written. A file that did not exist is put in place with a link that fails if a file appeared meanwhile, so it never replaces one. A symbolic link is resolved: the file it leads to is replaced, and the link stays a link.

### Disconnecting

Disconnect removes the adapter from Blossom's configuration at once, then takes Blossom's entries out of the file, with the same copy and the same atomic write. Events and `hooks`, or `blossom`, that this leaves empty are removed, so an event that held an empty list before connecting comes back without its key; the agents read both the same way. The file of Copilot CLI, which holds only Blossom's hooks, keeps `{"version": 1}` and is not deleted; that Copilot CLI reads such a file as one without hooks is supposed, not tried.

Undoing a connection is Disconnect. The backups hold every version Blossom replaced.

### What cannot be automated

It is said in the row of the agent in Settings, never in the introduction:

- Claude Code and Gemini CLI run hooks only in folders the user trusted.
- Codex runs hooks once the user trusts them in `/hooks`.
- The Cursor CLI may read hooks only from the `.cursor/hooks.json` of a project: a user reported that release 2026.11.05 on macOS never loads the user file, see [../roadmap/cursor.md](../roadmap/cursor.md). Blossom writes the user file, which the bundle that was read does load, and the row says how to put the hooks in a project.
- Copilot CLI skips every hook but those of its policy in a repository whose settings set `disableAllHooks`, and managed settings can allow managed hooks only. Whether it loads the hooks folder of the user in a folder it was not told to trust is not documented. The row says nothing of it until a check by hand does, see [../roadmap/copilot.md](../roadmap/copilot.md).
- Antigravity CLI writes no requirement in its documentation. Whether its hooks run inside its terminal sandbox, where the socket may be out of reach, is not documented; the row says nothing of it until a check by hand does, see [../roadmap/antigravity.md](../roadmap/antigravity.md).

### Finding the agents

The core looks for each agent when it starts and whenever the Agents pane opens.

- **The path of the user.** The login shell, `$SHELL -l -c`, or `/bin/zsh` without one, is asked for its `PATH` once per launch, with `HOME` and the path of the system, for 3 seconds at most; one that takes longer is killed with its process group and gives nothing.
- **Usual folders.** `~/.local/bin`, `~/.bun/bin`, `~/.npm-global/bin`, `/opt/homebrew/bin` and `/usr/local/bin`, and for Claude Code `~/.claude/local`, for OpenCode `~/.opencode/bin`.
- **Commands.** `claude`, `codex`, `gemini`, `cursor-agent`, `opencode`, `copilot`, `agy` and, for GitHub Actions, `gh`. An agent is found when one of the folders holds an executable file by that name. Nothing found is ever run, except `gh repo list` when the user asks for the repositories.

## Consequences

- A fresh install connects its agents from the introduction, without a file edited by hand.
- A user who keeps comments in the settings of Gemini CLI or in `hooks.json` of Cursor connects by hand, as the adapter README says, or takes the comments out.
- A user who sets `CODEX_HOME`, `GEMINI_CLI_HOME` or `COPILOT_HOME` connects by hand: Blossom writes the default folder, which the agent then does not read.
- Formatting outside Blossom's entries is kept. Blossom's entries are appended with the separator that came before the last entry of the list.
- A write of the agent itself between the second reading and the rename is lost. The window is the time of one rename; the backup holds the version before.
- The file Blossom puts in place is a new file: its extended attributes, its access control list and flags such as hidden are not carried over, and its group is the one of its folder.
- Repair of an agent keeps the entry of Blossom's configuration as it is, arguments included; only GitHub Actions takes new arguments, the repositories chosen.
- The backups grow with each write and are the user's to delete.
- The temporary file lives next to the agent's file for the time of the write.
- Rejected: showing what is written, as a diff or a confirmation, in the introduction. The maintainer rejected it: users do not want to review files. The documentation says what is written and where.
- Rejected: reading the file into a JSON value and writing it again. It changes the formatting, the order of keys and the text of numbers and escapes of the user's own entries.
- Rejected: backups next to the file. That writes outside the file of the agent.
- Rejected: asking the login shell at every start of an adapter; [commands.md](commands.md) stands for adapters.
