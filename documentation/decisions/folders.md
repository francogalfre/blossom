# A plugin reads a folder the user chose by its name

**Status:** accepted

## Context

[permissions.md](permissions.md) grants a plugin the paths its manifest names, and [listing.md](listing.md) left a plugin that should look at a folder of the user's choice with one way: ask for a fixed path, such as `~/.config/blossom/branch`, and have the user put a link there by hand. That is a step in a terminal, and the grant the Plugins pane shows is the path of the link, not the folder it leads to. The specification is "Folders the user picks" in [../roadmap/plugins.md](../roadmap/plugins.md).

## Decision

- **The manifest names the folders it needs**, next to `paths`: `{ "files": { "folders": [{ "name": "repository", "title": "Repository" }] } }`. A name is a lowercase letter and then lowercase letters, digits and hyphens, 32 at most, and no two are the same; a title is one plain line. `paths` may then be empty or left out.
- **Choosing is granting.** The Plugins pane offers "Choose…" for each folder, which opens the panel of the system on the home folder. The folder picked is that folder's grant, and the pane says so next to the button: "Choosing a folder lets the plugin read everything in it." "Forget" takes it back. Nothing is chosen until the user picks.
- **The host settles what was picked, once.** It follows every link in the path picked, and keeps the folder only if, followed, it is a folder strictly under the home folder: the home folder itself is refused, so is a folder outside it, and so is a file or a path that does not exist, each with a sentence in the pane. What is kept is the path it leads to, written `~/…`, and every read checks that the path kept still has no link in it, so a folder replaced by a link later, or a folder above it, is refused instead of moving the grant.
- **The plugin reads it by its name.** `{ "path": "@repository/.git/HEAD" }` is read as the folder kept plus the rest, with every rule of `read` and `list`: no `..`, links followed and the result still inside the folder, so a link inside that leads out is refused. A name with no folder chosen is `not_granted`. The host never tells the plugin where the folder is, though a file in it, such as `.git` of a worktree, may say so.
- **Kept with the other grants**, under `grants.folders` of the plugin in the configuration file, as a list of `{ "name", "path" }`, so a forgotten folder is written out. A module that stops asking for a folder loses it when it is described, and a module added over a plugin starts with none, as for the other grants.
- **Choosing or forgetting is a grant or a revocation**: it raises the generation of the plugin, throws its thread away and makes its indicator stale; forgetting also forgets the indicator.

## Consequences

- `plugins/branch` and `plugins/todos` no longer need a link: the user chooses the repository or the folder in settings.
- A chosen folder grants every file in it. A plugin that knows which files it reads, such as `plugins/manifest` and `plugins/outdated`, keeps its fixed paths and its link: choosing its folder would grant more than it reads, and `plugins/outdated` also reaches the network. A file the user picks is not built.
- The panel of the system starts at the home folder and can pick anything; the host, not the panel, decides what is kept.
- An older Blossom ignores `folders`, reads `paths` as empty, and answers `not_granted` to a name: the plugin loads and says what it misses.
- A folder that is deleted or moved after it was chosen is refused as `not_allowed` until the user chooses again; the pane still shows the path kept.
- Rejected: storing the path as picked and following links at each read, which lets a link changed later move the grant.
- Rejected: the home folder as a choice, which grants the keys, the mail and every other file of the user to one plugin.
- Rejected: security-scoped bookmarks, which only a sandboxed app needs.
